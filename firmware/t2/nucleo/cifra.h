#ifndef CIFRA_H
#define CIFRA_H
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>
void aes128(const uint8_t chave[16], const uint8_t entra[16], uint8_t sai[16]);
void cifra_esquece(void);                                                          /* apaga a subchave guardada */
void cmac(const uint8_t chave[16], const uint8_t *d, size_t n, uint8_t sai[16]);   /* AES-CMAC, RFC 4493 */
bool iguais(const uint8_t *a, const uint8_t *b, size_t n);                         /* tempo constante */
uint16_t crc16(const uint8_t *d, size_t n);                                        /* CCITT, início 0xFFFF */
#endif
