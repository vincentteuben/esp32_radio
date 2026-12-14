#include <Arduino.h>
void setup() { Serial.begin(115200); delay(1500); Serial.println("BANKOE M0: USB hardware smoke test"); }
void loop() { Serial.printf("BANKOE heartbeat: %lu ms\n", (unsigned long)millis()); delay(1000); }
