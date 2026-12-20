# UDSServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SocketServer](type-SocketServer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/UDSServer.xml)

Сервер Unix Domain Socket (UDS).

Сервер Unix Domain Socket (UDS). Прослушивает соединения по пути сокета и возвращает [StreamPeerUDS](type-StreamPeerUDS.md) при получении входящего соединения. Unix Domain Sockets обеспечивают межпроцессное взаимодействие на одной машине с использованием пространства имен файловой системы.
**Примечание:** Unix Domain Sockets доступны только в Unix-подобных системах (Linux, macOS и т. д.) и не поддерживаются в Windows.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-2881526010d68d"></a>

### `listen(path: String) → int`

[uds_server.cpp, строка 40](../source/core/0a683735564541.html#f1)

Перечисление результата `Error`

Прослушивает сокет по адресу `path`. Файл сокета будет создан по указанному пути.
**Примечание:** Файл сокета не должен существовать по указанному пути. Возможно, вам потребуется удалить существующий файл сокета перед вызовом этого метода.

<a id="entry-86688043f15072"></a>

### `take_connection() → StreamPeerUDS`

[uds_server.cpp, строка 52](../source/core/0a683735564541.html#f2)

Если соединение доступно, возвращает объект StreamPeerUDS, содержащий информацию о соединении.

## Реализация в исходниках

- [core/io/uds_server.cpp](../source/core/0a683735564541.html)
- [core/io/uds_server.h](../source/core/131f6b10ca1319.html)
