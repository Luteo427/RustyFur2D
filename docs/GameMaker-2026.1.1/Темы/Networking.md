# Networking

[Все разделы](../Темы.md)

<a id="p-4309adfec759"></a>

## Networking

GameMaker сетевые функции основаны на розетках, которые являются отраслевым стандартом на всех платформах. С розетками вы можете создавать как клиентов, так и серверов с помощью простого GML, который позволяет создать даже одну игру игрока с помощью модели клиента/сервера (что-то, что позволит легко добавить многопользователь позже).

Разделы страницы — Raw Functions, Packet Separation, Function Reference.

В основном, розетка — это объект, который может отправлять, получать, подключаться и слушать порты в сети.

Протокол UDP не связан, так что вы не подключаете розетки, вы вместо этого отправляете данные на IP-адрес и портируете напрямую используя network_send_udp.

Максимальный предел 1024 розетки на Windows, acOS и Ubuntu и 64 розетки на всех других платформах.

ПРИМЕЧАНИЕ GameMaker поддерживает IPv4 и IPv6 адреса на всех платформах, исключая Nintendo Switter, PlayStation 4 и PlayStation 5.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/Networking.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/Networking.htm)

<a id="p-9e8cde50fa0b"></a>

## network_connect

Эта функция посылает запрос на подключение к серверу.

[Сигнатура и параметры network_connect](../API/Networking.md#network_connect)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect.htm)

<a id="p-7fbefccbc6df"></a>

## network_connect_async

Эта функция посылает запрос на подключение к серверу.

[Сигнатура и параметры network_connect_async](../API/Networking.md#network_connect_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect_async.htm)

<a id="p-a3c9c06d3327"></a>

## network_connect_raw

Эта функция посылает запрос на подключение к серверу.

[Сигнатура и параметры network_connect_raw](../API/Networking.md#network_connect_raw)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect_raw.htm)

<a id="p-9bf614443c90"></a>

## network_connect_raw_async

Эта функция посылает запрос на подключение к серверу.

[Сигнатура и параметры network_connect_raw_async](../API/Networking.md#network_connect_raw_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect_raw_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect_raw_async.htm)

<a id="p-6902b5db0114"></a>

## network_create_server

Эта функция создает новый сетевой сервер для игры, используя один из разрешенных протоколов подключения (см. константы, перечисленные ниже).

[Сигнатура и параметры network_create_server](../API/Networking.md#network_create_server)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_server.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_server.htm)

<a id="p-688f39572065"></a>

## network_create_server_raw

Эта функция создает новый сетевой сервер для игры, используя один из разрешенных протоколов подключения (см. константы, перечисленные ниже).

[Сигнатура и параметры network_create_server_raw](../API/Networking.md#network_create_server_raw)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_server_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_server_raw.htm)

<a id="p-a6cf0e6f5e6f"></a>

## network_create_socket

Эта функция создает новую разъемную точку для вашей игры, чтобы общаться по сети.

[Сигнатура и параметры network_create_socket](../API/Networking.md#network_create_socket)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_socket.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_socket.htm)

<a id="p-5e00fbdd5cfd"></a>

## network_create_socket_ext

Эта функция создает новую разъемную точку для вашей игры, чтобы общаться по сети.

[Сигнатура и параметры network_create_socket_ext](../API/Networking.md#network_create_socket_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_socket_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_socket_ext.htm)

<a id="p-1a955e8daba8"></a>

## network_destroy

Эта функция удаляет сетевое соединение с разъемом из игры и освобождает любую память, связанную с розеткой. Как таковая вы должны использовать эту функцию, когда вам больше не нужно соединить розетки, иначе разблокировки, как в случае любого динамического ресурса, приведут к утечке памяти.

[Сигнатура и параметры network_destroy](../API/Networking.md#network_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_destroy.htm)

<a id="p-7d176a274d73"></a>

## network_resolve

Эта функция возвращает IP-адрес данного URL.

[Сигнатура и параметры network_resolve](../API/Networking.md#network_resolve)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_resolve.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_resolve.htm)

<a id="p-60d4c48860d6"></a>

## network_send_broadcast

Эта функция передает данные от буфера на местном уровне к ряду IP адресов (более подробную информацию о буферах см. в Buffers).

[Сигнатура и параметры network_send_broadcast](../API/Networking.md#network_send_broadcast)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_broadcast.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_broadcast.htm)

<a id="p-27fabcf5be81"></a>

## network_send_packet

Эта функция посылает данные "пакет" через сеть.

[Сигнатура и параметры network_send_packet](../API/Networking.md#network_send_packet)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_packet.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_packet.htm)

<a id="p-4b2b7346b519"></a>

## network_send_raw

Эта функция посылает "полный" пакет данных через сеть.

[Сигнатура и параметры network_send_raw](../API/Networking.md#network_send_raw)

Разделы страницы — Options Argument.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_raw.htm)

<a id="p-2163e60b402f"></a>

## network_send_udp

Эта функция посылает данные по сети с использованием UDP на сервер.

[Сигнатура и параметры network_send_udp](../API/Networking.md#network_send_udp)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_udp.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_udp.htm)

<a id="p-18ca3136bc6f"></a>

## network_send_udp_raw

Эта функция посылает данные по сети с использованием UDP на сервер.

[Сигнатура и параметры network_send_udp_raw](../API/Networking.md#network_send_udp_raw)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_udp_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_udp_raw.htm)

<a id="p-6a42509313fa"></a>

## network_set_config

С помощью функции можно установить различные конфигурации сети.

[Сигнатура и параметры network_set_config](../API/Networking.md#network_set_config)

Разделы страницы — Timeout, Non-Blocking Sockets, Reliable UDP, TCP Timeout, Multicast, Message Size Limit.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_set_config.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_set_config.htm)

<a id="p-ca124c6107cb"></a>

## network_set_timeout

С помощью функции можно установить время для чтения и записи данных на сервер/с сервера через данное розетку. Обратите внимание, что время выключения не генерирует никакого типа события, поэтому вам нужно будет самостоятельно справляться с тайм-аутами с помощью охранной сигнализации (например).

[Сигнатура и параметры network_set_timeout](../API/Networking.md#network_set_timeout)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_set_timeout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_set_timeout.htm)
