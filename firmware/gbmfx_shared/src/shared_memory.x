MEMORY
{
    SRAM3      : ORIGIN = 0x30040000, LENGTH = 32K
    SRAM4      : ORIGIN = 0x38000000, LENGTH = 64K
}

SECTIONS
{
    .sram3 :
    {
        *(.sram3.embassy_shared_data)
        *(.sram3)
    } > SRAM3
}