# MultiplayerPeerExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerPeer](type-MultiplayerPeer.md) → [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiplayerPeerExtension.xml)

Класс, который можно унаследовать для реализации пользовательских сетевых уровней многопользовательского API через GDExtension.

Этот класс предназначен для наследования от плагина GDExtension для реализации пользовательских сетевых слоев для API многопользовательского режима (например, WebRTC). Все методы ниже **должны** быть реализованы для рабочей реализации пользовательского многопользовательского режима. См. также [MultiplayerAPI](type-MultiplayerAPI.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-41a22ca847635e"></a>

### `_close() → void`

Модификаторы `virtual required`

Вызывается, когда многопользовательский пир должен быть немедленно закрыт (см. `MultiplayerPeer.close`).

<a id="entry-64eed337197193"></a>

### `_disconnect_peer(peer: int, force: bool) → void`

Модификаторы `virtual required`

Вызывается, когда подключенный `peer` должен быть принудительно отключен (см. `MultiplayerPeer.disconnect_peer`).

<a id="entry-7357e7302062a9"></a>

### `_get_available_packet_count() → int`

Модификаторы `virtual required const`

Вызывается, когда [MultiplayerAPI](type-MultiplayerAPI.md) внутренне запрашивает доступное количество пакетов.

<a id="entry-a7d8f91b23b6d2"></a>

### `_get_connection_status() → int`

Модификаторы `virtual required const`

Перечисление результата `MultiplayerPeer.ConnectionStatus`

Вызывается при запросе статуса соединения на [MultiplayerPeer](type-MultiplayerPeer.md) (см. `MultiplayerPeer.get_connection_status`).

<a id="entry-603e9666fcd26c"></a>

### `_get_max_packet_size() → int`

Модификаторы `virtual required const`

Вызывается, когда [MultiplayerAPI](type-MultiplayerAPI.md) запрашивает максимально допустимый размер пакета (в байтах).

<a id="entry-682b1b8d675198"></a>

### `_get_packet(r_buffer: const uint8_t **, r_buffer_size: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Вызывается, когда [MultiplayerAPI](type-MultiplayerAPI.md) необходимо получить пакет, при этом `r_buffer_size` представляет собой размер двоичного файла `r_buffer` в байтах.

<a id="entry-2e5c93324bf242"></a>

### `_get_packet_channel() → int`

Модификаторы `virtual required const`

Вызывается для получения канала, по которому был получен следующий доступный пакет. См. `MultiplayerPeer.get_packet_channel`.

<a id="entry-2267d62e0efc0a"></a>

### `_get_packet_mode() → int`

Модификаторы `virtual required const`

Перечисление результата `MultiplayerPeer.TransferMode`

Вызывается для получения режима передачи, который удаленный узел использовал для отправки следующего доступного пакета. См. `MultiplayerPeer.get_packet_mode`.

<a id="entry-8a06542b1fdb49"></a>

### `_get_packet_peer() → int`

Модификаторы `virtual required const`

Вызывается при запросе идентификатора [MultiplayerPeer](type-MultiplayerPeer.md), отправившего последний пакет (см. `MultiplayerPeer.get_packet_peer`).

<a id="entry-ffa5f840c8b344"></a>

### `_get_packet_script() → PackedByteArray`

Модификаторы `virtual`

Вызывается, когда пакет должен быть получен [MultiplayerAPI](type-MultiplayerAPI.md), если `_get_packet` не реализован. Используйте это при расширении этого класса через GDScript.

<a id="entry-1f316849488fc9"></a>

### `_get_transfer_channel() → int`

Модификаторы `virtual required const`

Вызывается, когда используемый канал передачи считывается на этом [MultiplayerPeer](type-MultiplayerPeer.md) (см. `MultiplayerPeer.transfer_channel`).

<a id="entry-99b5f03a0312c7"></a>

### `_get_transfer_mode() → int`

Модификаторы `virtual required const`

Перечисление результата `MultiplayerPeer.TransferMode`

Вызывается, когда используемый режим передачи считывается на этом [MultiplayerPeer](type-MultiplayerPeer.md) (см. `MultiplayerPeer.transfer_mode`).

<a id="entry-25f0edd0d89409"></a>

### `_get_unique_id() → int`

Модификаторы `virtual required const`

Вызывается, когда запрашивается уникальный идентификатор этого [MultiplayerPeer](type-MultiplayerPeer.md) (см. `MultiplayerPeer.get_unique_id`). Значение должно быть между `1` и `2147483647`.

<a id="entry-36f55a7719002e"></a>

### `_is_refusing_new_connections() → bool`

Модификаторы `virtual const`

Вызывается, когда на этом [MultiplayerPeer](type-MultiplayerPeer.md) запрашивается статус «отклонить новые подключения» (см. `MultiplayerPeer.refuse_new_connections`).

<a id="entry-426f4666e06a58"></a>

### `_is_server() → bool`

Модификаторы `virtual required const`

Вызывается, когда запрашивается статус «is server» в [MultiplayerAPI](type-MultiplayerAPI.md). См. `MultiplayerAPI.is_server`.

<a id="entry-92a1786abbc04f"></a>

### `_is_server_relay_supported() → bool`

Модификаторы `virtual const`

Вызывается для проверки, может ли сервер работать как ретранслятор в текущей конфигурации. См. `MultiplayerPeer.is_server_relay_supported`.

<a id="entry-4cac63e6cf6236"></a>

### `_poll() → void`

Модификаторы `virtual required`

Вызывается при опросе [MultiplayerAPI](type-MultiplayerAPI.md). См. `MultiplayerAPI.poll`.

<a id="entry-1d5e80415a386e"></a>

### `_put_packet(buffer: const uint8_t*, buffer_size: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Вызывается, когда необходимо отправить пакет через [MultiplayerAPI](type-MultiplayerAPI.md), при этом `buffer_size` — размер двоичного файла `buffer` в байтах.

<a id="entry-d1ac1f136347fc"></a>

### `_put_packet_script(buffer: PackedByteArray) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Вызывается, когда пакет должен быть отправлен [MultiplayerAPI](type-MultiplayerAPI.md), если `_put_packet` не реализован. Используйте это при расширении этого класса через GDScript.

<a id="entry-25fc83f8e7c87e"></a>

### `_set_refuse_new_connections(enable: bool) → void`

Модификаторы `virtual`

Вызывается, когда на этом [MultiplayerPeer](type-MultiplayerPeer.md) установлен статус «отклонять новые подключения» (см. `MultiplayerPeer.refuse_new_connections`).

<a id="entry-455037d97da5ac"></a>

### `_set_target_peer(peer: int) → void`

Модификаторы `virtual required`

Вызывается, когда для этого [MultiplayerPeer](type-MultiplayerPeer.md) задан целевой одноранговый узел (см. `MultiplayerPeer.set_target_peer`).

<a id="entry-36ccbf9e24740e"></a>

### `_set_transfer_channel(channel: int) → void`

Модификаторы `virtual required`

Вызывается, когда для этого [MultiplayerPeer](type-MultiplayerPeer.md) задан используемый канал (см. `MultiplayerPeer.transfer_channel`).

<a id="entry-1c467240eed062"></a>

### `_set_transfer_mode(mode: int) → void`

Модификаторы `virtual required`

Аргумент `mode` · Перечисление `MultiplayerPeer.TransferMode`

Вызывается, когда на этом [MultiplayerPeer](type-MultiplayerPeer.md) установлен режим передачи (см. `MultiplayerPeer.transfer_mode`).

## Реализация в исходниках

- [scene/main/multiplayer_peer.cpp](../source/scene/95b7fc77b5d890.html)
