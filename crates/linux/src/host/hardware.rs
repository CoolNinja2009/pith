use pith_core::Hardware;

const MEMINFO: &str = "/proc/meminfo";
const TOTAL_KEY: &str = "MemTotal:";
const KIB_PER_MIB: u64 = 1024;

fn total_kib() -> Option<u64> {
    std::fs::read_to_string(MEMINFO)
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix(TOTAL_KEY))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

pub fn hardware() -> Hardware {
    Hardware::detect(total_kib().unwrap_or(0) / KIB_PER_MIB)
}
