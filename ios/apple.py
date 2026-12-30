#!/usr/bin/env python3
"""Запускает команду xtool так, чтобы Apple видела современную версию macOS.

    ios/apple.py xtool auth login --mode password

Вспомогательный сервер xtool называет себя macOS 10.12.6, и Apple отвечает таким ошибкой 503:
https://github.com/xtool-org/xtool/issues/538. Этот посредник слушает только 127.0.0.1, живёт, пока
работает команда, и меняет одну строку в ответе /v3/client_info. Остальное передаёт как есть, а если сервер занят, повторяет.
Одинаковые запросы, отправленные разом, объединяет в один.
Самому xtool 2.0.0-beta.5 нужна ещё правка https://github.com/xtool-org/xtool/pull/567 (ошибка -20970).
Пароль здесь не проходит: xtool шлёт его прямо в Apple. Удалить, когда xtool исправит это сам.
"""
import json
import os
import re
import select
import socket
import ssl
import subprocess
import sys
import threading
import time

SERVER = "ani.sidestore.io"
SYSTEM = "<Mac OS X;26.6;25F84>"
PAUSES = (1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6)  # секунды между попытками, когда сервер занят
FRESH = 10  # секунд: код в ответе быстро стареет, но на соседние запросы годится
ASKING = threading.Lock()
ANSWERS = {}


def head(sock):
    data = b""
    while b"\r\n\r\n" not in data:
        part = sock.recv(65536)
        if not part or len(data) > 1 << 20:
            return None, b""
        data += part
    top, rest = data.split(b"\r\n\r\n", 1)
    return top.decode("latin-1").split("\r\n"), rest


def talk(local, remote):
    """Постоянное соединение: передаёт в обе стороны, пока одна не закроется."""
    while True:
        ready = [remote] if remote.pending() else select.select([local, remote], [], [], 60)[0]
        if not ready:
            raise TimeoutError("сервер молчит")
        for source in ready:
            part = source.recv(65536)
            if not part:
                return
            (local if source is remote else remote).sendall(part)


def patiently(ask):
    """Сервер бывает перегружен. Повторяем только запросы к нему: в Apple отсюда ничего не уходит."""
    for pause in PAUSES:
        try:
            return ask()
        except OSError as error:
            print(f"Сервер данных устройства занят ({error}), жду {pause} с…", file=sys.stderr)
            time.sleep(pause)
    return ask()


def exchange(message):
    """Обычный запрос: возвращает ответ целиком. Ответ 5xx считается временным сбоем."""
    with connect(10) as remote:
        remote.sendall(message)
        answer = b""
        while part := remote.recv(65536):
            answer += part
    status = answer.split(b"\r\n", 1)[0].decode("latin-1")
    if not re.match(r"HTTP/1\.[01] [1-4]\d\d", status):
        raise OSError(status or "пустой ответ")
    return answer


def shared(message):
    """xtool шлёт много одинаковых запросов сразу, и сервер отвечает 503. Спрашиваем по одному, свежий ответ раздаём всем."""
    with ASKING:
        asked, answer = ANSWERS.get(message, (0, b""))
        if time.monotonic() - asked > FRESH or not answer:
            answer = patiently(lambda: exchange(message))
            ANSWERS[message] = (time.monotonic(), answer)
        return answer


def connect(timeout):
    plain = socket.create_connection((SERVER, 443), timeout=timeout)
    try:
        return ssl.create_default_context().wrap_socket(plain, server_hostname=SERVER)
    except BaseException:
        plain.close()
        raise


def client_info():
    from urllib.request import Request, urlopen

    request = Request(f"https://{SERVER}/v3/client_info", headers={"User-Agent": "xtool"})
    with urlopen(request, timeout=10) as answer:
        info = json.load(answer)
    info["client_info"], count = re.subn(r"<(?:Mac OS X|macOS);[^>]*>", SYSTEM, info["client_info"])
    if count != 1:
        raise ValueError("сервер ответил в незнакомом виде")
    return json.dumps(info).encode()


def serve(local):
    with local:
        try:
            lines, rest = head(local)
            if not lines:
                return
            if lines[0].split(" ")[1].split("?")[0] == "/v3/client_info":
                body = patiently(client_info)
                local.sendall(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n"
                              b"Content-Length: %d\r\n\r\n" % len(body) + body)
                return
            socketed = any(line.lower().startswith("upgrade:") for line in lines)
            skip = ("host:",) if socketed else ("host:", "connection:")
            lines = [lines[0], f"Host: {SERVER}"] + [x for x in lines[1:] if not x.lower().startswith(skip)]
            if not socketed:
                lines.append("Connection: close")
            size = next((int(x.split(":")[1]) for x in lines if x.lower().startswith("content-length:")), 0)
            while len(rest) < size:
                part = local.recv(65536)
                if not part:
                    return
                rest += part
            message = "\r\n".join(lines).encode("latin-1") + b"\r\n\r\n" + rest
            if not socketed:
                return local.sendall(shared(message))
            with patiently(lambda: connect(10)) as remote:
                remote.sendall(message)
                talk(local, remote)
        except (OSError, ValueError, KeyError, IndexError) as error:
            print(f"Посредник: {error}", file=sys.stderr)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    listener = socket.create_server(("127.0.0.1", 0))

    def accept():
        while True:
            threading.Thread(target=serve, args=(listener.accept()[0],), daemon=True).start()

    threading.Thread(target=accept, daemon=True).start()
    env = dict(os.environ, XTL_OMNISETTE_URL=f"http://127.0.0.1:{listener.getsockname()[1]}")
    try:
        sys.exit(subprocess.run(sys.argv[1:], env=env).returncode)
    except KeyboardInterrupt:
        sys.exit(130)


main()
