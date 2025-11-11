MEMORY
{
  /* nRF52840: 1MB Flash, 256KB RAM */
  /* Baremetal mode - no bootloader */
  FLASH : ORIGIN = 0x00000000, LENGTH = 1024K
  RAM   : ORIGIN = 0x20000000, LENGTH = 262144
}
