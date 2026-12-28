/**
 * Use this instead of an exited child's pid, which the system can give to another process at once.
 * It fits Node's signed 32 bits but exceeds Linux's PID_MAX_LIMIT (2^22) and macOS's PID_MAX (99,999).
 * On 64-bit Windows the three levels of the client ID table hold at most 512 × 512 × 256 entries.
 * OpenProcess rounds down to a multiple of four, so this pid would still need slot 2^28.
 */
export const DEAD_PID = 2 ** 30;
