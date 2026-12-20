# SocketServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SocketServer.xml)

Абстрактный класс для серверов, работающих на основе сокетов.

Сервер сокетов.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-56221bca7b9c3f"></a>

### `is_connection_available() → bool`

[socket_server.cpp, строка 69](../source/core/15389a323192eb.html#f3)

Модификаторы `const`

Возвращает `true`, если соединение доступно для принятия.

<a id="entry-3464be3da4ac19"></a>

### `is_listening() → bool`

[socket_server.cpp, строка 63](../source/core/15389a323192eb.html#f2)

Модификаторы `const`

Возвращает `true`, если сервер в данный момент прослушивает соединения.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[socket_server.cpp, строка 80](../source/core/15389a323192eb.html#f4)

Перестает слушать.

<a id="entry-3dd5c84f0cfe19"></a>

### `take_socket_connection() → StreamPeerSocket`

Если соединение доступно, возвращает объект StreamPeerSocket с установленным соединением.

## Реализация в исходниках

- [core/io/socket_server.cpp](../source/core/15389a323192eb.html)
- [core/io/socket_server.h](../source/core/6bec9c8daabd85.html)
