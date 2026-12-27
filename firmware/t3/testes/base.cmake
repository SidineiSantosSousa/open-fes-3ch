# Cada linha de base.txt é o resumo do arquivo da T2 de onde saiu uma cópia mudada daqui. Se o da T2 mudar, a cópia ficou para trás.
file(STRINGS ${BASE} LINHAS REGEX "^[0-9a-f]")
foreach(l ${LINHAS})
  string(REGEX MATCH "^([0-9a-f]+) +(.+)$" _ "${l}")
  set(era ${CMAKE_MATCH_1})
  set(arquivo ${CMAKE_MATCH_2})
  # o fim de linha não conta: uma cópia antiga no Windows ainda pode ter o dele
  file(READ ${T2}/${arquivo} texto)
  string(REPLACE "\r\n" "\n" texto "${texto}")
  string(SHA256 agora "${texto}")
  if(NOT agora STREQUAL era)
    message(SEND_ERROR "t2/${arquivo} mudou depois de copiado para a T3. Veja se a mudança vale aqui, leve-a para a cópia e atualize base.txt com ${agora}")
  endif()
endforeach()
