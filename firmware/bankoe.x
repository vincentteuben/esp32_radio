/* Same layout as esp-hal, except bankoe-memory reserves the RF engine bank. */
INCLUDE "bankoe-memory.x"
INCLUDE "alias.x"
INCLUDE "esp32s3.x"
INCLUDE "hal-defaults.x"
ASSERT(_stack_start <= 0x3FCC0000, "BANKOE sample bank overlaps the stack");
