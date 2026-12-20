# TCPServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SocketServer](type-SocketServer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TCPServer.xml)

TCP-сервер.

TCP-сервер. Слушает соединения на порту и возвращает [StreamPeerTCP](type-StreamPeerTCP.md) при получении входящего соединения.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5cbe4b138d9b2d"></a>

### `get_local_port() → int`

[tcp_server.cpp, строка 63](../source/core/1300a12d170dbe.html#f2)

Модификаторы `const`

Возвращает локальный порт, который прослушивает этот сервер.

<a id="entry-a1597781085a1d"></a>

### `listen(port: int, bind_address: String = "*") → int`

[tcp_server.cpp, строка 41](../source/core/1300a12d170dbe.html#f1)

Перечисление результата `Error`

Прослушивание на `port`, привязанному к `bind_address`.
Если `bind_address` установлен как `"*"` (по умолчанию), сервер будет прослушивать все доступные адреса (как IPv4, так и IPv6).
Если `bind_address` установлен как `"0.0.0.0"` (для IPv4) или `"::"` (для IPv6), сервер будет прослушивать все доступные адреса, соответствующие этому типу IP.
Если `bind_address` установлен на любой допустимый адрес (например, `"192.168.1.101"`, `"::1"` и т. д.), сервер будет прослушивать только интерфейс с этим адресом (или выдаст ошибку, если интерфейса с указанным адресом не существует).

<a id="entry-76cf51d44d1d5a"></a>

### `take_connection() → StreamPeerTCP`

[tcp_server.cpp, строка 69](../source/core/1300a12d170dbe.html#f3)

Если соединение доступно, возвращает StreamPeerTCP с соединением.

## Реализация в исходниках

- [core/io/tcp_server.cpp](../source/core/1300a12d170dbe.html)
- [core/io/tcp_server.h](../source/core/3bc8aa4c0be152.html)
