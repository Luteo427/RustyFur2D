# PacketPeerExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PacketPeerExtension.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7357e7302062a9"></a>

### `_get_available_packet_count() → int`

Модификаторы `virtual required const`

Обработчик операции `PacketPeer.get_available_packet_count`. Контракт базового метода приведён ниже.

Возвращает количество пакетов, доступных в данный момент в кольцевом буфере.

<a id="entry-603e9666fcd26c"></a>

### `_get_max_packet_size() → int`

Модификаторы `virtual required const`

Точка входа реализации PacketPeerExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-682b1b8d675198"></a>

### `_get_packet(r_buffer: const uint8_t **, r_buffer_size: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обработчик операции `PacketPeer.get_packet`. Контракт базового метода приведён ниже.

Получает необработанный пакет.

<a id="entry-1d5e80415a386e"></a>

### `_put_packet(buffer: const uint8_t*, buffer_size: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обработчик операции `PacketPeer.put_packet`. Контракт базового метода приведён ниже.

Отправляет необработанный пакет.

## Реализация в исходниках

- [core/io/packet_peer.cpp](../source/core/5071c6e2ef2442.html)
