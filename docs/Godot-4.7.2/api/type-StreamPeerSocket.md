# StreamPeerSocket

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerSocket.xml)

Абстрактный базовый класс для взаимодействия с сокетными потоками.

StreamPeerSocket — это абстрактный базовый класс, определяющий общее поведение для потоков, передаваемых через сокеты.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-574b5226bafd92"></a>

### `disconnect_from_host() → void`

[stream_peer_socket.cpp, строка 184](../source/core/c6ee0ceb3415c7.html#f4)

Отключение от хоста.

<a id="entry-65ca05cb5945dd"></a>

### `get_status() → int`

[stream_peer_socket.cpp, строка 180](../source/core/c6ee0ceb3415c7.html#f3)

Модификаторы `const`

Перечисление результата `StreamPeerSocket.Status`

Возвращает статус соединения.

<a id="entry-edd935a3a18edf"></a>

### `poll() → int`

[stream_peer_socket.cpp, строка 37](../source/core/c6ee0ceb3415c7.html#f0)

Перечисление результата `Error`

Опрашивает сокет, обновляя его состояние. См. `get_status`.

## Константы и перечисления

<a id="entry-ae57557d20c995"></a>

### `STATUS_NONE`

Значение `0` · Перечисление `Status`

Начальное состояние [StreamPeerSocket](type-StreamPeerSocket.md). Это также состояние после разрыва соединения.

<a id="entry-5dea391a248469"></a>

### `STATUS_CONNECTING`

Значение `1` · Перечисление `Status`

Статус, представляющий собой [StreamPeerSocket](type-StreamPeerSocket.md), подключающийся к хосту.

<a id="entry-448539fa337276"></a>

### `STATUS_CONNECTED`

Значение `2` · Перечисление `Status`

Статус, представляющий собой [StreamPeerSocket](type-StreamPeerSocket.md), подключенный к хосту.

<a id="entry-8fb645626f135d"></a>

### `STATUS_ERROR`

Значение `3` · Перечисление `Status`

Статус, указывающий на наличие ошибки в объекте [StreamPeerSocket](type-StreamPeerSocket.md).

## Реализация в исходниках

- [core/io/stream_peer_socket.compat.inc](../source/core/e4cbb322354262.html)
- [core/io/stream_peer_socket.cpp](../source/core/c6ee0ceb3415c7.html)
