import AksaraCore
import Foundation

/// Словарь загружается в фоне один раз на расширение.
public enum Dictionary {
    @MainActor private static var loading: Task<Engine, Never>?

    @MainActor public static func engine() async -> Engine {
        if let loading { return await loading.value }
        let task = Task.detached(priority: .userInitiated) {
            func read(_ name: String) -> String {
                let url = Bundle.module.url(forResource: name, withExtension: "tsv", subdirectory: "Resources")
                return url.flatMap { try? String(contentsOf: $0, encoding: .utf8) } ?? ""
            }
            return Engine(packs: [read("words"), read("kamus")], bigrams: read("bigrams"))
        }
        loading = task
        return await task.value
    }
}

/// Сколько памяти занимает расширение по счёту системы: по этому числу она его и закрывает.
public func memoryFootprint() -> Double {
    var info = task_vm_info_data_t()
    var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
    let result = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
        }
    }
    return result == KERN_SUCCESS ? Double(info.phys_footprint) / 1_048_576 : -1
}
