ENTRY(Reset_Handler)
_estack = ORIGIN(RAM) + LENGTH(RAM);
MEMORY
{
  FLASH (rx) : ORIGIN = 0x08000000, LENGTH = 59K   /* as 5 páginas finais guardam chave, ajustes e contagem de partidas */
  RAM (rwx)  : ORIGIN = 0x20000000, LENGTH = 8K
}
SECTIONS
{
  .isr_vector : { KEEP(*(.isr_vector)) } > FLASH
  .text : { *(.text*) *(.rodata*) . = ALIGN(4); } > FLASH
  .data : { _sdata = .; *(.data*) . = ALIGN(4); _edata = .; } > RAM AT > FLASH
  _sidata = LOADADDR(.data);
  .bss (NOLOAD) : { _sbss = .; *(.bss*) *(COMMON) . = ALIGN(4); _ebss = .; } > RAM
  .noinit (NOLOAD) : { *(.noinit*) . = ALIGN(4); } > RAM      /* a partida não zera: atravessa o reinício pelo cão */
  .pilha (NOLOAD) : { . = . + 2K; } > RAM            /* garante espaço de pilha: a ligação falha se não couber */
  /DISCARD/ : { *(.ARM.exidx*) }
}
