MEMORY
{
  /* nRF52840: 1MB Flash, 256KB RAM */
  /* MCUBoot bootloader takes first 32KB (0x0-0x7FFF) */
  /* Image header at 0x8000-0x801F (32 bytes) */
  FLASH : ORIGIN = 0x00008020, LENGTH = 992K
  RAM   : ORIGIN = 0x20000008, LENGTH = 262136
}
