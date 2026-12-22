/* Cabo do PC (J5). Só para a bancada, com carga artificial. Os mesmos quadros do Bluetooth, sem o módulo no meio. */
#ifndef PC_H
#define PC_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
void pc_inicia(void);
bool pc_le(void);                              /* trata no máximo uma linha; verdadeiro: tratou */
bool pc_envia(const uint8_t *d, size_t n);     /* a placa só fala quando o PC pergunta ou está em sessão */
#endif
