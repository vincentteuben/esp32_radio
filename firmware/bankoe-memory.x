/* Adapted from esp-hal 1.2.3 ESP32-S3 memory.x (MIT OR Apache-2.0).
   The CPU0 stack and static IRAM/DRAM stop BEFORE [0x3FCC0000,0x3FCD0000).
   No second core, heap or PSRAM is used by BANKOE. */
RESERVE_ICACHE = 0x4000;
RESERVE_DCACHE = 0x8000;
VECTORS_SIZE = 0x400;
MEMORY
{
  vectors_seg (RX) : ORIGIN = 0x40370000 + RESERVE_ICACHE, len = VECTORS_SIZE
  iram_seg (RX) : ORIGIN = 0x40370000 + RESERVE_ICACHE + VECTORS_SIZE, len = 0x403B0000 - (0x40370000 + RESERVE_ICACHE + VECTORS_SIZE)
  dram2_seg (RW) : ORIGIN = 0x3FCDB700, len = 0x3FCED710 - 0x3FCDB700
  dram_seg (RW) : ORIGIN = 0x3FC88000, len = 0x3FCC0000 - 0x3FC88000
  dcache_reclaimed_seg (RW) : ORIGIN = 0x3FCF0000, len = 0x3FD00000 - 0x3FCF0000 - RESERVE_DCACHE
  irom_seg (RX) : ORIGIN = 0x42000020, len = 32M - 0x20
  drom_seg (R) : ORIGIN = 0x3C000020, len = 32M - 0x20
  rtc_fast_seg (RWX) : ORIGIN = 0x600FE000, len = 8k
  rtc_slow_seg (RW) : ORIGIN = 0x50000000, len = 8k
}
