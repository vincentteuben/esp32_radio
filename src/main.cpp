#include <Arduino.h>

void setup() {
    Serial.begin(115200);
    delay(1500);
#ifdef BANKOE_NODE_ID
    Serial.printf("BANKOE M0: NODE %u | USB hardware smoke test | RF disabled (not initialized)\n",
                  static_cast<unsigned>(BANKOE_NODE_ID));
#else
    Serial.println("BANKOE M0: USB hardware smoke test");
#endif
}

void loop() {
#ifdef BANKOE_NODE_ID
    Serial.printf("BANKOE NODE %u heartbeat: %lu ms\n",
                  static_cast<unsigned>(BANKOE_NODE_ID),
                  static_cast<unsigned long>(millis()));
#else
    Serial.printf("BANKOE heartbeat: %lu ms\n", (unsigned long)millis());
#endif
    delay(1000);
}
