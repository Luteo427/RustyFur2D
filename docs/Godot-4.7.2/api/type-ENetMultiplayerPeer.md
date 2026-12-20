# ENetMultiplayerPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerPeer](type-MultiplayerPeer.md) → [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/enet/doc_classes/ENetMultiplayerPeer.xml)

Реализация MultiplayerPeer с использованием библиотеки [ENet](http://enet.bespin.org/index.html).

Реализация MultiplayerPeer, которая должна быть передана `MultiplayerAPI.multiplayer_peer` после инициализации в качестве клиента, сервера или сетки. События затем можно обрабатывать, подключаясь к сигналам [MultiplayerAPI](type-MultiplayerAPI.md). См. [ENetConnection](type-ENetConnection.md) для получения дополнительной информации о библиотеке-оболочке ENet.
**Примечание:** ENet использует только UDP, а не TCP. При переадресации порта сервера для того, чтобы сделать ваш сервер доступным в общедоступном Интернете, вам нужно переадресовать только порт сервера в UDP. Вы можете использовать класс [UPNP](type-UPNP.md), чтобы попытаться автоматически переадресовать порт сервера при запуске сервера.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [High-level multiplayer](../manual/tutorials/networking/high_level_multiplayer.html)
- [API documentation on the ENet website](http://enet.bespin.org/usergroup0.html)

## Методы

<a id="entry-a194b53dd8a919"></a>

### `add_mesh_peer(peer_id: int, host: ENetConnection) → int`

[enet_multiplayer_peer.cpp, строка 120](../source/modules/c9c1a8b414c206.html#f7)

Перечисление результата `Error`

Добавьте новый удаленный узел с указанным `peer_id`, подключенный к указанному `host`.
**Примечание:** `host` должен иметь ровно одного узла в состоянии `ENetPacketPeer.STATE_CONNECTED`.

<a id="entry-b173d7e946cda0"></a>

### `create_client(address: String, port: int, channel_count: int = 0, in_bandwidth: int = 0, out_bandwidth: int = 0, local_port: int = 0) → int`

[enet_multiplayer_peer.cpp, строка 79](../source/modules/c9c1a8b414c206.html#f5)

Перечисление результата `Error`

Создайте клиента, который подключается к серверу по адресу `address`, используя указанный `port`. Указанный адрес должен быть либо полностью определенным доменным именем (например, `"www.example.com"`), либо IP-адресом в формате IPv4 или IPv6 (например, `"192.168.1.1"`). `port` — это порт, который прослушивает сервер. Параметр `channel_count` можно использовать для указания количества каналов ENet, выделенных для соединения. Параметры `in_bandwidth` и `out_bandwidth` можно использовать для ограничения входящей и исходящей пропускной способности указанным количеством байт в секунду. Значение по умолчанию 0 означает неограниченную пропускную способность. Обратите внимание, что ENet будет стратегически отбрасывать пакеты на определенных сторонах соединения между одноранговыми узлами, чтобы гарантировать, что пропускная способность однорангового узла не будет перегружена. Параметры пропускной способности также определяют размер окна соединения, что ограничивает количество надежных пакетов, которые могут передаваться в любой момент времени. Возвращает `OK`, если клиент был создан, `ERR_ALREADY_IN_USE`, если этот экземпляр ENetMultiplayerPeer уже имеет открытое соединение (в этом случае вам нужно сначала вызвать `MultiplayerPeer.close`) или `ERR_CANT_CREATE`, если клиент не может быть создан. Если указан `local_port`, клиент также будет прослушивать указанный порт; это полезно для некоторых методов обхода NAT.

<a id="entry-fdde40208a8112"></a>

### `create_mesh(unique_id: int) → int`

[enet_multiplayer_peer.cpp, строка 111](../source/modules/c9c1a8b414c206.html#f6)

Перечисление результата `Error`

Инициализируйте этот [MultiplayerPeer](type-MultiplayerPeer.md) в режиме сетки. Предоставленный `unique_id` будет использоваться как уникальный идентификатор локальной одноранговой сети после назначения в качестве `MultiplayerAPI.multiplayer_peer`. В конфигурации сетки вам нужно будет вручную настроить каждый новый одноранговый узел с помощью [ENetConnection](type-ENetConnection.md) перед вызовом `add_mesh_peer`. Хотя этот метод более продвинут, он позволяет лучше контролировать процесс подключения (например, при работе с NAT punch-through) и лучше распределять сетевую нагрузку (которая в противном случае была бы более обременительной для сервера).

<a id="entry-80d358dc572d5a"></a>

### `create_server(port: int, max_clients: int = 32, max_channels: int = 0, in_bandwidth: int = 0, out_bandwidth: int = 0) → int`

[enet_multiplayer_peer.cpp, строка 62](../source/modules/c9c1a8b414c206.html#f4)

Перечисление результата `Error`

Создайте сервер, который прослушивает соединения через `port`. Порт должен быть доступным, неиспользуемым портом в диапазоне от 0 до 65535. Обратите внимание, что порты ниже 1024 являются привилегированными и могут потребовать повышенных прав в зависимости от платформы. Чтобы изменить интерфейс, который прослушивает сервер, используйте `set_bind_ip`. IP по умолчанию — это подстановочный знак `"*"`, который прослушивает все доступные интерфейсы. `max_clients` — это максимальное количество клиентов, которые разрешены одновременно, можно использовать любое число до 4095, хотя достижимое количество одновременных клиентов может быть намного меньше и зависит от приложения. Дополнительные сведения о параметрах пропускной способности см. в `create_client`. Возвращает `OK`, если сервер был создан, `ERR_ALREADY_IN_USE`, если у этого экземпляра ENetMultiplayerPeer уже есть открытое соединение (в этом случае сначала необходимо вызвать `MultiplayerPeer.close`), или `ERR_CANT_CREATE`, если сервер не удалось создать.

<a id="entry-b0e5dc4af6fb00"></a>

### `get_peer(id: int) → ENetPacketPeer`

[enet_multiplayer_peer.cpp, строка 459](../source/modules/c9c1a8b414c206.html#f24)

Модификаторы `const`

Возвращает [ENetPacketPeer](type-ENetPacketPeer.md), связанный с указанным `id`.

<a id="entry-dbdfdf2decc022"></a>

### `set_bind_ip(ip: String) → void`

[enet_multiplayer_peer.cpp, строка 497](../source/modules/c9c1a8b414c206.html#f29)

IP, используемый при создании сервера. По умолчанию он установлен на подстановочный знак `"*"`, который привязывается ко всем доступным интерфейсам. Указанный IP должен быть в формате адреса IPv4 или IPv6, например: `"192.168.1.1"`.

## Свойства

<a id="entry-f1fd4c45d2d160"></a>

### `host`

Тип `ENetConnection` · Чтение `get_host`

Базовый [ENetConnection](type-ENetConnection.md) создается после `create_client` и `create_server`.

## Дополнительные методы в дампе Windows

<a id="entry-47dce6151789a0"></a>

### `get_host() → ENetConnection`

[enet_multiplayer_peer.cpp, строка 453](../source/modules/c9c1a8b414c206.html#f23)

Возвращает значение свойства `host`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/enet/enet_multiplayer_peer.cpp](../source/modules/c9c1a8b414c206.html)
- [modules/enet/enet_multiplayer_peer.h](../source/modules/34787699f21e85.html)
