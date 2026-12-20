# ENetConnection

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/enet/doc_classes/ENetConnection.xml)

Класс-оболочка для [ENetHost](http://enet.bespin.org/group__host.html).

Целью ENet является обеспечение относительно тонкого, простого и надежного уровня сетевой связи поверх UDP (протокола пользовательских датаграмм).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [API documentation on the ENet website](http://enet.bespin.org/usergroup0.html)

## Методы

<a id="entry-5a1566b82596e1"></a>

### `bandwidth_limit(in_bandwidth: int = 0, out_bandwidth: int = 0) → void`

[enet_connection.cpp, строка 206](../source/modules/79f86044cef50c.html#f9)

Регулирует ограничения пропускной способности хоста.

<a id="entry-3ddc9d3b3fa20f"></a>

### `broadcast(channel: int, packet: PackedByteArray, flags: int) → void`

[enet_connection.cpp, строка 40](../source/modules/79f86044cef50c.html#f0)

Ставит в очередь `packet` для отправки всем пирам, связанным с хостом, по указанному `channel`. См. константы [ENetPacketPeer](type-ENetPacketPeer.md) `FLAG_*` для доступных флагов пакетов.

<a id="entry-57e9c585b882e0"></a>

### `channel_limit(limit: int) → void`

[enet_connection.cpp, строка 211](../source/modules/79f86044cef50c.html#f10)

Ограничивает максимально допустимые каналы будущих входящих подключений.

<a id="entry-196d1cc1fe679e"></a>

### `compress(mode: int) → void`

[enet_connection.cpp, строка 221](../source/modules/79f86044cef50c.html#f12)

Аргумент `mode` · Перечисление `ENetConnection.CompressionMode`

Устанавливает метод сжатия, используемый для сетевых пакетов. Они имеют разные компромиссы скорости сжатия и пропускной способности, вам может потребоваться проверить, какой из них лучше всего подходит для вашего варианта использования, если вы вообще используете сжатие.
**Примечание:** Большинство сетевых схем игр предполагают частую отправку множества небольших пакетов (размером менее 4 КБ каждый). Если вы сомневаетесь, рекомендуется сохранить алгоритм сжатия по умолчанию, так как он лучше всего работает с этими небольшими пакетами.
**Примечание:** Режим сжатия должен быть установлен на одно и то же значение как на сервере, так и на всех его клиентах. Клиенты не смогут подключиться, если режим сжатия, установленный на клиенте, отличается от установленного на сервере.

<a id="entry-53693bcd0c7efe"></a>

### `connect_to_host(address: String, port: int, channels: int = 0, data: int = 0) → ENetPacketPeer`

[enet_connection.cpp, строка 84](../source/modules/79f86044cef50c.html#f4)

Инициирует соединение с внешним `address`, используя указанный `port` и выделяя запрошенные `channels`. Необязательные `data` могут быть переданы во время соединения в виде 32-битного целого числа.
**Примечание:** Перед вызовом этого метода необходимо вызвать либо `create_host`, либо `create_host_bound` на обоих концах.

<a id="entry-f882dd0d50637b"></a>

### `create_host(max_peers: int = 32, max_channels: int = 0, in_bandwidth: int = 0, out_bandwidth: int = 0) → int`

[enet_connection.cpp, строка 70](../source/modules/79f86044cef50c.html#f2)

Перечисление результата `Error`

Создает ENetHost, который допускает до `max_peers` подключенных одноранговых узлов, каждый из которых выделяет до `max_channels` каналов, опционально ограничивая пропускную способность до `in_bandwidth` и `out_bandwidth` (если больше нуля).
Этот метод привязывает случайный доступный динамический порт UDP на хост-машине к *неуказанному* адресу. Используйте `create_host_bound`, чтобы указать адрес и порт.
**Примечание:** Для установления соединения необходимо создать хост как на клиенте, так и на сервере.

<a id="entry-d2b03198523781"></a>

### `create_host_bound(bind_address: String, bind_port: int, max_peers: int = 32, max_channels: int = 0, in_bandwidth: int = 0, out_bandwidth: int = 0) → int`

[enet_connection.cpp, строка 46](../source/modules/79f86044cef50c.html#f1)

Перечисление результата `Error`

Создает ENetHost, привязанный к заданным `bind_address` и `bind_port`, который допускает до `max_peers` подключенных одноранговых узлов, каждый из которых выделяет до `max_channels` каналов, опционально ограничивая пропускную способность до `in_bandwidth` и `out_bandwidth` (если больше нуля).
**Примечание:** Для установления соединения необходимо создать хост как на клиенте, так и на сервере.

<a id="entry-e1ee188a6f0bd9"></a>

### `destroy() → void`

[enet_connection.cpp, строка 74](../source/modules/79f86044cef50c.html#f3)

Уничтожает хост и все связанные с ним ресурсы.

<a id="entry-8a6d71ffad2564"></a>

### `dtls_client_setup(hostname: String, client_options: TLSOptions = null) → int`

[enet_connection.cpp, строка 296](../source/modules/79f86044cef50c.html#f20)

Перечисление результата `Error`

Настройте этот ENetHost для использования пользовательского расширения Godot, разрешающего шифрование DTLS для клиентов ENet. Вызовите это перед `connect_to_host`, чтобы ENet подключался с использованием DTLS, проверяя сертификат сервера по `hostname`. Вы можете передать необязательный параметр `client_options`, чтобы настроить доверенные центры сертификации или отключить проверку общего имени. См. `TLSOptions.client` и `TLSOptions.client_unsafe`.

<a id="entry-41e49077cb141f"></a>

### `dtls_server_setup(server_options: TLSOptions) → int`

[enet_connection.cpp, строка 277](../source/modules/79f86044cef50c.html#f18)

Перечисление результата `Error`

Настройте этот ENetHost для использования пользовательского расширения Godot, разрешающего шифрование DTLS для серверов ENet. Вызовите его сразу после `create_host_bound`, чтобы ENet ожидал, что пиры будут подключаться с использованием DTLS. См. `TLSOptions.server`.

<a id="entry-32cb64e95f0779"></a>

### `flush() → void`

[enet_connection.cpp, строка 201](../source/modules/79f86044cef50c.html#f8)

Отправляет все поставленные в очередь пакеты на указанном хосте своим назначенным одноранговым узлам.

<a id="entry-5cbe4b138d9b2d"></a>

### `get_local_port() → int`

[enet_connection.cpp, строка 254](../source/modules/79f86044cef50c.html#f15)

Модификаторы `const`

Возвращает локальный порт, к которому привязан данный одноранговый узел.

<a id="entry-fa550e72cbe4e8"></a>

### `get_max_channels() → int`

[enet_connection.cpp, строка 249](../source/modules/79f86044cef50c.html#f14)

Модификаторы `const`

Возвращает максимальное количество каналов, разрешенных для подключенных одноранговых узлов.

<a id="entry-01f240619f8152"></a>

### `get_peers() → ENetPacketPeer[]`

[enet_connection.cpp, строка 262](../source/modules/79f86044cef50c.html#f16)

Возвращает список пиров, связанных с этим хостом.
**Примечание:** Этот список может включать некоторые пиры, которые не полностью подключены или все еще отключаются.

<a id="entry-51fe9896d3a2d1"></a>

### `pop_statistic(statistic: int) → float`

[enet_connection.cpp, строка 226](../source/modules/79f86044cef50c.html#f13)

Аргумент `statistic` · Перечисление `ENetConnection.HostStatistic`

Возвращает и сбрасывает статистику хоста.

<a id="entry-3203648b5a67ac"></a>

### `refuse_new_connections(refuse: bool) → void`

[enet_connection.cpp, строка 287](../source/modules/79f86044cef50c.html#f19)

Настраивает сервер DTLS на автоматическое удаление новых подключений.
**Примечание:** Этот метод актуален только после вызова `dtls_server_setup`.

<a id="entry-3bb356365f8e6d"></a>

### `service(timeout: int = 0) → Array`

[enet_connection.cpp, строка 163](../source/modules/79f86044cef50c.html#f6)

Ожидает событий в этом соединении и пересылает пакеты между хостом и его одноранговыми узлами с заданным `timeout` (в миллисекундах). Возвращаемый [Array](type-Array.md) будет иметь 4 элемента. `EventType`, [ENetPacketPeer](type-ENetPacketPeer.md), который сгенерировал событие, данные, связанные с событием (если есть), канал, связанный с событием (если есть). Если сгенерированное событие — `EVENT_RECEIVE`, полученный пакет будет поставлен в очередь в связанный [ENetPacketPeer](type-ENetPacketPeer.md).
Регулярно вызывайте эту функцию для обработки подключений, отключений и получения новых пакетов.
**Примечание:** Этот метод должен вызываться на обоих концах, вовлеченных в событие (отправляющие и принимающие хосты).

<a id="entry-141246eab9fd20"></a>

### `socket_send(destination_address: String, destination_port: int, packet: PackedByteArray) → void`

[enet_connection.cpp, строка 342](../source/modules/79f86044cef50c.html#f24)

Отправляет `packet` в пункт назначения с адреса и порта, которые в данный момент связаны с этим экземпляром ENetConnection.
Это полезно, поскольку служит для создания записей в таблицах маршрутизации NAT на всех устройствах между этим связанным экземпляром и общедоступным Интернетом, позволяя маршрутизировать пакеты подключения потенциального клиента обратно через устройство(а) NAT между общедоступным Интернетом и этим хостом.
Для этого требуется предварительное знание адреса и порта связи потенциального клиента, видимых общедоступным Интернетом, после того, как все устройства NAT обработали свой запрос на подключение. Эту информацию можно получить с помощью службы [STUN](https://en.wikipedia.org/wiki/STUN), и она должна быть передана вашему хосту сущностью, которая не является потенциальным клиентом. Это никогда не сработает для клиента за симметричным NAT из-за природы алгоритма маршрутизации симметричного NAT, поскольку его IP и порт не могут быть известны заранее.

## Константы и перечисления

<a id="entry-a19446e2f0f402"></a>

### `COMPRESS_NONE`

Значение `0` · Перечисление `CompressionMode`

Без сжатия. Это использует большую часть полосы пропускания, но имеет преимущество в том, что требует наименьшего количества ресурсов ЦП. Этот параметр также может быть использован для упрощения отладки сети с помощью таких инструментов, как Wireshark.

<a id="entry-42a522d07a5154"></a>

### `COMPRESS_RANGE_CODER`

Значение `1` · Перечисление `CompressionMode`

Встроенное кодирование диапазона ENet. Хорошо работает на небольших пакетах, но не является самым эффективным алгоритмом на пакетах размером более 4 КБ.

<a id="entry-864f963ce2d9c2"></a>

### `COMPRESS_FASTLZ`

Значение `2` · Перечисление `CompressionMode`

[FastLZ](https://fastlz.org/) сжатие. Этот вариант использует меньше ресурсов ЦП по сравнению с `COMPRESS_ZLIB`, за счет использования большей пропускной способности.

<a id="entry-af01328a23f416"></a>

### `COMPRESS_ZLIB`

Значение `3` · Перечисление `CompressionMode`

[Сжатие Zlib](https://www.zlib.net/). Этот вариант использует меньшую пропускную способность по сравнению с `COMPRESS_FASTLZ`, за счет использования большего количества ресурсов ЦП.

<a id="entry-f87aeb946ab03e"></a>

### `COMPRESS_ZSTD`

Значение `4` · Перечисление `CompressionMode`

[Zstandard](https://facebook.github.io/zstd/) сжатие. Обратите внимание, что этот алгоритм не очень эффективен на пакетах размером менее 4 КБ. Поэтому в большинстве случаев рекомендуется использовать другие алгоритмы сжатия.

<a id="entry-e30b8a4407abc9"></a>

### `EVENT_ERROR`

Значение `-1` · Перечисление `EventType`

Произошла ошибка во время `service`. Скорее всего, вам придется `destroy` хост и создать его заново.

<a id="entry-fbbe733f566514"></a>

### `EVENT_NONE`

Значение `0` · Перечисление `EventType`

В течение указанного срока не произошло ни одного события.

<a id="entry-c4f6ed810dfaf4"></a>

### `EVENT_CONNECT`

Значение `1` · Перечисление `EventType`

Запрос на подключение, инициированный enet_host_connect, завершен. Массив будет содержать пир )peer(, который успешно подключился.

<a id="entry-6ea519deb17079"></a>

### `EVENT_DISCONNECT`

Значение `2` · Перечисление `EventType`

Пир отключился. Это событие генерируется при успешном завершении отключения, инициированного `ENetPacketPeer.peer_disconnect`, если истекло время ожидания пира или если истекло время ожидания запроса на подключение, инициализированного `connect_to_host`. Массив будет содержать пир, который отключился. Поле данных содержит предоставленные пользователем данные, описывающие отключение, или 0, если ничего не доступно.

<a id="entry-2f1ad477a5052b"></a>

### `EVENT_RECEIVE`

Значение `3` · Перечисление `EventType`

Пакет получен от пиров. Массив будет содержать пир, отправивший пакет, и номер канала, на котором был получен пакет. Полученный пакет будет поставлен в очередь в связанный [ENetPacketPeer](type-ENetPacketPeer.md).

<a id="entry-590172f006a9d9"></a>

### `HOST_TOTAL_SENT_DATA`

Значение `0` · Перечисление `HostStatistic`

Всего передано данных.

<a id="entry-0b5533731c7c6f"></a>

### `HOST_TOTAL_SENT_PACKETS`

Значение `1` · Перечисление `HostStatistic`

Общее количество отправленных UDP-пакетов.

<a id="entry-26c1823fadd49f"></a>

### `HOST_TOTAL_RECEIVED_DATA`

Значение `2` · Перечисление `HostStatistic`

Всего получено данных.

<a id="entry-e97a397cc92f2d"></a>

### `HOST_TOTAL_RECEIVED_PACKETS`

Значение `3` · Перечисление `HostStatistic`

Общее количество полученных UDP-пакетов.

## Реализация в исходниках

- [modules/enet/enet_connection.cpp](../source/modules/79f86044cef50c.html)
- [modules/enet/enet_connection.h](../source/modules/66c9eb79d24dc9.html)
