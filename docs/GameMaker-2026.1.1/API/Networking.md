# Networking

[Алфавитный указатель](../Функции.md)

## network_connect

`network_connect(socket, url, port)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить запрос на подключение к серверу. Функция получает идентификатор розетки для подключения и требует, чтобы вы дали IP-адрес для подключения как к порту, так и через него, и если соединение не имеет значения менее 0 будет возвращено. Это соединение использует специальный протокол, который обеспечивает только GameMaker игры, соединяющие друг с другом, однако если вам нужно подключиться к серверу, который не является игрой GameMaker, вы можете использовать network_connect_raw().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `url` | `String` | Обязательный | URL или IP для подключения. |
| `port` | `Real` | Обязательный | Порт, к которому можно подключаться. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send a request to connect to a server. The function takes the socket id to connect through and requires you to give the IP address to connect to as well as the port to connect through, and if the connection fails a value of less than 0 will be returned. This connection uses a special protocol that ensures only GameMaker games connect to each other, however if you need to connect to a server that is not a GameMaker game, you can use network_connect_raw().

`socket` — The id of the socket to use.

`url` — The URL or IP to connect to.

`port` — The port to connect to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы не можете использовать эту функцию на HTML5. Для webSockets использовать функцию Async.
- Эта функция использует розетку, похожую на ТКП (т.е. network_socket_tcp). Она может также работать с другими типами розеток, но это не гарантировано.
- Для подключения (см. network_create_socket) требуется ID сети Socket, а также адрес IP для подключения к (строке, может быть IPv4 или IPv6), а также порт для подключения.
- Соединение использует специальный протокол, который обеспечивает только GameMaker соединение между собой, однако, если вам нужно подключиться к серверу, который не является игрой GameMaker, вы можете использовать network_connect_raw.
- Обратите внимание, что по умолчанию функция синхронизирована, так что ваша игра может показаться "вздрагивающей" по мере создания соединения.

[Карточка темы](../Темы/Networking.md#p-9e8cde50fa0b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect.htm)

## network_connect_async

`network_connect_async(socket, url, port)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить запрос на подключение к серверу. Функция получает идентификатор розетки для подключения и требует, чтобы вы дали IP-адрес для подключения как к порту, так и через него, и если соединение не имеет значения менее 0, будет возвращено. Соединение использует специальный протокол, который обеспечивает только GameMaker игры, соединяющие друг с другом, однако если вам нужно подключаться к серверу, который не является игрой GameMaker, вы можете использовать network_connect_raw_async().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `url` | `String` | Обязательный | URL или IP для подключения. |
| `port` | `Real` | Обязательный | Порт, к которому можно подключаться. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send a request to connect to a server. The function takes the socket id to connect through and requires you to give the IP address to connect to as well as the port to connect through, and if the connection fails a value of less than 0 will be returned. The connection uses a special protocol that ensures only GameMaker games connect to each other, however if you need to connect to a server that is not a GameMaker game, you can use network_connect_raw_async().

`socket` — The id of the socket to use.

`url` — The URL or IP to connect to.

`port` — The port to connect to.

</details>

**Особенности применения**

- Учтенные адреса веб-Сокета с использованием IPv6 должны быть заключены в квадратные скобки, например: [адрес: 1234]" или "ws://[адрес:1234]/".
- Эта функция использует розетку, похожую на ТКП (т.е. network_socket_tcp). Она может также работать с другими типами розеток, но это не гарантировано.
- Функция принимает ID сети Socket для подключения через (см. network_create_socket) и требует, чтобы вы дали IP-адрес для подключения к (строке, может быть IPv4 или IPv6), а также порт для подключения.
- Соединение использует специальный протокол, который обеспечивает только GameMaker соединение между собой, однако, если вам нужно подключиться к серверу, который не является игрой GameMaker, вы можете использовать network_connect_raw_async.

[Карточка темы](../Темы/Networking.md#p-7fbefccbc6df) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect_async.htm)

## network_connect_raw

`network_connect_raw(socket, url, port)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить запрос на подключение к серверу. Функция принимает идентификатор розетки для подключения и требует, чтобы вы дали IP адрес для подключения к, а также порт для подключения, и если соединение не работает, значение менее 0 будет возвращено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `url` | `String` | Обязательный | URL или IP для подключения. |
| `port` | `Real` | Обязательный | Порт, к которому можно подключаться. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send a request to connect to a server. The function takes the socket id to connect through and requires you to give the IP address to connect to as well as the port to connect through, and if the connection fails a value of less than 0 will be returned.

`socket` — The id of the socket to use.

`url` — The URL or IP to connect to.

`port` — The port to connect to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы не можете использовать эту функцию на HTML5. Для webSockets использовать функцию Async.
- Эта функция использует розетку, похожую на ТКП (т.е. network_socket_tcp). Она может также работать с другими типами розеток, но это не гарантировано.
- Для подключения (см. network_create_socket) используется идентификатор розетки, и требуется, чтобы IP-адрес подключался к (строке, может быть IPv4 или IPv6), а также к порту для подключения.
- Разница между этой функцией и network_connect заключается в том, что эта функция может подключаться к любому серверу и ничего не делает с необработанными данными, так что вы должны применять протоколы сами на конце сервера.
- Обратите внимание, что по умолчанию функция синхронизирована, так что ваша игра может показаться "вздрагивающей" по мере создания соединения.

[Карточка темы](../Темы/Networking.md#p-a3c9c06d3327) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect_raw.htm)

## network_connect_raw_async

`network_connect_raw_async(socket, url, port)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить запрос на подключение к серверу. Функция принимает идентификатор розетки для подключения и требует, чтобы вы дали IP адрес для подключения к, а также порт для подключения, и если соединение не работает, значение менее 0 будет возвращено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `url` | `String` | Обязательный | URL или IP для подключения. |
| `port` | `Real` | Обязательный | Порт, к которому можно подключаться. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send a request to connect to a server. The function takes the socket id to connect through and requires you to give the IP address to connect to as well as the port to connect through, and if the connection fails a value of less than 0 will be returned.

`socket` — The id of the socket to use.

`url` — The URL or IP to connect to.

`port` — The port to connect to.

</details>

**Особенности применения**

- Учтенные адреса веб-Сокета с использованием IPv6 должны быть заключены в квадратные скобки, например: [адрес: 1234]" или "ws://[адрес:1234]/".
- Эта функция использует розетку, похожую на ТКП (т.е. network_socket_tcp). Она может также работать с другими типами розеток, но это не гарантировано.
- Функция принимает ID сети Socket для подключения через (см. network_create_socket) и требует, чтобы вы дали IP-адрес для подключения к (строке, может быть IPv4 или IPv6), а также порт для подключения.
- Разница между этой функцией и network_connect_async заключается в том, что эта функция может подключаться к любому серверу и ничего не делает с необработанными данными, а это означает, что вы должны применять протоколы сами на конце сервера.

[Карточка темы](../Темы/Networking.md#p-9bf614443c90) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_connect_raw_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_connect_raw_async.htm)

## network_create_server

`network_create_server(type, port, max_client)` → `Real`

**Статус** — Pure=`false`.

Эта функция используется для создания нового сетевого сервера для вашей игры, используя один из разрешенных протоколов подключения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SocketType` | Обязательный | Тип сервера, который нужно создать. |
| `port` | `Real` | Обязательный | Порт, который будет использоваться сервером. |
| `max_client` | `Real` | Обязательный | Максимальное число клиентов, которые могут подключаться одновременно. |

Подсказка имён компилятора — `network_create_server(type, port, maxclients)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a new network server for your game, using one of the permitted connection protocols.

`type` — The type of server to create.

`port` — The port that the server will use.

`max_client` — The maximum number of clients that can connect at once.

</details>

**Особенности применения**

- Максимальный предел 1024 розетки на Windows, acOS и Ubuntu и 64 розетки на всех других платформах.
- Вы поставляете тип сервера, затем даете ему порт для использования, и, наконец, количество максимальных подключений, которые должны быть разрешены в любой момент времени для сервера (отметьте, что этот номер зависит от вас, но слишком много подключенных клиентов установят сеть или устройство процессор не сможет идентифицировать обработку этого числа игроков, поэтому используйте с осторожностью).
- Когда вам больше не нужен сервер, удалите его из памяти с network_destroy.

[Карточка темы](../Темы/Networking.md#p-6902b5db0114) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_server.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_server.htm)

## network_create_server_raw

`network_create_server_raw(type, port, max_client)` → `Real`

**Статус** — Pure=`false`.

Эта функция используется для создания нового сервера сети для игры, используя один из разрешенных протоколов подключения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SocketType` | Обязательный | Тип сервера, который нужно создать. |
| `port` | `Real` | Обязательный | Порт, который будет использоваться сервером. |
| `max_client` | `Real` | Обязательный | Максимальное число клиентов, которые могут подключаться одновременно. |

Подсказка имён компилятора — `network_create_server_raw(type, port, maxclients)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a new raw network server for your game, using one of the permitted connection protocols.

`type` — The type of server to create.

`port` — The port that the server will use.

`max_client` — The maximum number of clients that can connect at once.

</details>

**Особенности применения**

- Вы поставляете тип сервера, затем даете ему порт для использования, и, наконец, количество максимальных подключений, которые должны быть разрешены в любой момент времени для сервера (отметьте, что этот номер зависит от вас, но слишком много подключенных клиентов установят сеть или устройство процессор не сможет идентифицировать обработку этого числа игроков, поэтому используйте с осторожностью).
- Когда вам больше не нужен сервер, удалите его из памяти с network_destroy.
- Так как это создает «роу» сервер, он не будет принимать и использовать какие-либо встроенные GameMaker заголовки данных для связи, и поэтому вы должны использовать функции network_send_raw() и network_send_udp_raw() для отправки неформированных данных на созданный сервер.

[Карточка темы](../Темы/Networking.md#p-688f39572065) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_server_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_server_raw.htm)

## network_create_socket

`network_create_socket(type)` → `Id.Socket`

**Статус** — Pure=`false`.

Эта функция создает новую разъемную точку для вашей игры, чтобы общаться по сети. Функция возвращает уникальный идентификатор для розетки, или значение менее 0, если соединение не работает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SocketType` | Обязательный | Тип соединения розетки для создания. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new client socket for your game to communicate over the network. The function returns a unique id for the socket, or a value of less than 0 if the connection fails.

`type` — The type of socket connection to create.

</details>

**Особенности применения**

- TIP Вы можете использовать IP "127,0,0.1" для подключения к тому же устройству, которое управляет игрой.
- Максимальный предел 1024 розетки на Windows, acOS и Ubuntu и 64 розетки на всех других платформах.
- Вы должны определить тип розетки (см. список констант ниже), и функция возвратит уникальный идентификатор для этой розетки, который должен использоваться для всех дополнительных функций ссылки на эту розетку, или значение менее 0, если соединение не работает.

[Карточка темы](../Темы/Networking.md#p-a6cf0e6f5e6f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_socket.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_socket.htm)

## network_create_socket_ext

`network_create_socket_ext(type, port)` → `Id.Socket`

**Статус** — Pure=`false`.

Эта функция создает новую разъемную точку для вашей игры, чтобы общаться по сети. Функция возвращает уникальный идентификатор для розетки, или значение менее 0, если соединение не работает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.SocketType` | Обязательный | Тип соединения розетки для создания. |
| `port` | `Real` | Обязательный | Порт, который следует использовать |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new client socket for your game to communicate over the network. The function returns a unique id for the socket, or a value of less than 0 if the connection fails.

`type` — The type of socket connection to create.

`port` — The port to use

</details>

**Особенности применения**

- Вы должны определить тип розетки (см. список констант ниже) и предоставить порт для использования, и функция возвратит уникальный идентификатор, который должен использоваться для всех дополнительных функций ссылки на эту розетку, или значение менее 0, если соединение не работает.

[Карточка темы](../Темы/Networking.md#p-5e00fbdd5cfd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_create_socket_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_create_socket_ext.htm)

## network_destroy

`network_destroy(socket)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить сетевое подключение из игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove a network socket connection from your game.

`socket` — The id of the socket to remove.

</details>

[Карточка темы](../Темы/Networking.md#p-1a955e8daba8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_destroy.htm)

## network_resolve

`network_resolve(url)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает IP-адрес данного URL.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | URL для получения IP. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the IP address of the given URL.

`url` — The URL to get the IP of.

</details>

[Карточка темы](../Темы/Networking.md#p-7d176a274d73) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_resolve.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_resolve.htm)

## network_send_broadcast

`network_send_broadcast(socket, port, buffer, size)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно передавать данные из буфера в диапазон IP адресов. Функция возвращает количество байтов отправленных данных или число меньше 0, если отправка не состоялась.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `port` | `Real` | Обязательный | Порт, который будет использоваться сервером. |
| `buffer` | `Id.Buffer` | Обязательный | Идентификатор буфера, чтобы получить данные. |
| `size` | `Real` | Обязательный | Размер (в байтах) данных. |

Подсказка имён компилятора — `network_send_broadcast(socket, port, bufferid, size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can broadcast the data from a buffer locally to a range of IP addresses. The function will return the number of bytes of data sent, or a number less than 0 if the send has failed.

`socket` — The id of the socket to use.

`port` — The port that the server will use.

`buffer` — The id of the buffer to get the data from.

`size` — The size (in bytes) of the data.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция будет работать только в случае использования UDP - ваш сервер должен быть UDP, и ваш клиент должен иметь узел клиента UDP с network_create_socket_ext, чтобы получать любые передачи от сервера.
- ПРИМЕЧАНИЕ Эта функция не будет работать, когда она используется в проекте, осуществляемом по целевому показателю HTML5.
- Диапазон действия ограничивается диапазоном действия устройства, работающего на сервере, таким образом, если ПУ устройства составляет 92.168.11.130, то данные будут транслироваться по дальности 92.168.11*.

[Карточка темы](../Темы/Networking.md#p-60d4c48860d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_broadcast.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_broadcast.htm)

## network_send_packet

`network_send_packet(socket, buffer, size)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить данные "упаковка" через сеть. Функция возвращает количество байтов отправленных данных или число меньше 0, если отправка не прошла. Обратите внимание, что окончательный размер данных, посылаемых этой функцией, будет также включать информацию заголовков GameMaker, которая представляет собой дополнительно 12 байтов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `buffer` | `Id.Buffer` | Обязательный | Идентификатор буфера, чтобы получить данные. |
| `size` | `Real` | Обязательный | Размер (в байтах) данных. |

Подсказка имён компилятора — `network_send_packet(socket, bufferid, size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send a data "packet" through the network. The function will return the number of bytes of data sent, or a number less than 0 if the send has failed. Note that the final size of the data being sent by this function will also include the GameMaker header information, which is an additional 12 bytes.

`socket` — The id of the socket to use.

`buffer` — The id of the buffer to get the data from.

`size` — The size (in bytes) of the data.

</details>

**Особенности применения**

- Вы не должны смешивать использование постоянных и первичных функций в вашей игре, поскольку это вызовет проблемы. Это означает связь с network_connect, вы должны использовать network_send_packet, а для network_connect_raw - network_send_raw.
- Эта функция использует розетку, похожую на ТКП (т.е. network_socket_tcp). Она может также работать с другими типами розеток, но это не гарантировано.
- Функция принимает ID сети Socket для подключения и затем вы поставляете Buffer, который содержит данные, которые должны быть отправлены (более подробную информацию об буферах см. Reference - Buffers) и, наконец, размер (в байтах) пакета данных.
- Пакеты, отправленные с этой функцией, формируются таким образом, чтобы игра GameMaker, получающая данные, могла «расщеплять» пакеты правильно, и функция возвращает количество байт отправленных данных или число меньше 0, если отправка не состоялась.

[Карточка темы](../Темы/Networking.md#p-27fabcf5be81) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_packet.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_packet.htm)

## network_send_raw

`network_send_raw(socket, buffer, size, [options])` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить «ролевой» пакет данных через сеть. Функция возвращает количество байт отправленных данных или число меньше 0, если отправка не состоялась. Заметьте, что данные отправлены «роу», т.е. они не были оформлены каким-либо образом на GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `buffer` | `Id.Buffer` | Обязательный | Идентификатор буфера, чтобы получить данные. |
| `size` | `Real` | Обязательный | Размер (в байтах) данных. |
| `options` | `Real` | Необязательный | Факультативная система флагов, которая влияет на порядок отправки данных. |

Подсказка имён компилятора — `network_send_raw(socket, bufferid, size, options*)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send a "raw" data packet through the network. The function will return the number of bytes of data sent, or a number less than 0 if the send has failed. Note that the data is sent "raw", i.e. it is not formatted by GameMaker in any way.

`socket` — The id of the socket to use.

`buffer` — The id of the buffer to get the data from.

`size` — The size (in bytes) of the data.

`options` — Optional flags to affect how the data is sent.

</details>

**Особенности применения**

- Вы не должны смешивать использование постоянных и первичных функций в вашей игре, поскольку это вызовет проблемы. Это означает связь с network_connect, вы должны использовать network_send_packet, а для network_connect_raw - network_send_raw.
- Эта функция использует розетку, похожую на ТКП (т.е. network_socket_tcp). Она может также работать с другими типами розеток, но это не гарантировано.
- Функция принимает ID сети Socket для подключения и затем вы должны предоставить Buffer, который содержит данные, которые должны быть отправлены (для дополнительной информации об буферах см. Reference - Buffers) и, наконец, размер (в байтах) пакета данных.
- Отправленные данные ни в коем случае не составляют на GameMaker, и приемные устройства будут получать данные как поток, что означает, что вам придется идентифицировать их самостоятельно.

[Карточка темы](../Темы/Networking.md#p-4b2b7346b519) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_raw.htm)

## network_send_udp

`network_send_udp(socket, url, port, buffer, size)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить данные по сети с помощью UDP на сервер. Функция возвращает количество байтов отправленных данных или число меньше 0, если отправка не прошла. Обратите внимание, что окончательный размер данных, посылаемых этой функцией, будет также включать информацию заголовков GameMaker, которая является дополнительным 12 байтами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `url` | `String` | Обязательный | Урл или IP для подключения. |
| `port` | `Real` | Обязательный | Порт, к которому можно подключаться. |
| `buffer` | `Id.Buffer` | Обязательный | Идентификатор буфера, чтобы получить данные. |
| `size` | `Real` | Обязательный | Размер (в байтах) данных. |

Подсказка имён компилятора — `network_send_udp(socket, URL, port, bufferid, size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send data over the network using UDP to a server. The function will return the number of bytes of data sent, or a number less than 0 if the send has failed. Note that the final size of the data being sent by this function will also include the GameMaker header information, which is an additional 12 bytes.

`socket` — The id of the socket to use.

`url` — The url or IP to connect to.

`port` — The port to connect to.

`buffer` — The id of the buffer to get the data from.

`size` — The size (in bytes) of the data.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать, когда она используется в проекте, осуществляемом по целевому показателю HTML5, и проекты HTML5 не смогут получить UDP.
- Эта функция использует UDP-подобную розетку (т.е. network_socket_udp). Она может также работать с другими типами розеток, но это не гарантировано.
- Функция принимает ID сети Socket для подключения через URL и порт для использования.
- UDP "не имеет связи" в том смысле, что вы не делаете подключения, вы просто отправляете пакет непосредственно на IP, и сервер получает входные данные с IP-адреса и должен иметь дело с ним "как есть".

[Карточка темы](../Темы/Networking.md#p-2163e60b402f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_udp.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_udp.htm)

## network_send_udp_raw

`network_send_udp_raw(socket, url, port, buffer, size)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно отправить данные по сети с использованием UDP на сервер. Функция возвращает количество байтов отправленных данных или число меньше 0, если отправка не состоялась. Обратите внимание, что данные отправлены с помощью UDP, т.е. она никоим образом не оформлена на GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `url` | `String` | Обязательный | Урл или IP для подключения. |
| `port` | `Real` | Обязательный | Порт, к которому можно подключаться. |
| `buffer` | `Id.Buffer` | Обязательный | Идентификатор буфера, чтобы получить данные. |
| `size` | `Real` | Обязательный | Размер (в байтах) данных. |

Подсказка имён компилятора — `network_send_udp_raw(socket, URL, port, bufferid, size)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can send data over the network using UDP to a server. The function will return the number of bytes of data sent, or a number less than 0 if the send has failed. Note that the data is sent "raw", i.e. it is not formatted by GameMaker in any way.

`socket` — The id of the socket to use.

`url` — The url or IP to connect to.

`port` — The port to connect to.

`buffer` — The id of the buffer to get the data from.

`size` — The size (in bytes) of the data.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать, когда она используется в проекте, осуществляемом по целевому показателю HTML5, и проекты HTML5 не смогут получить UDP.
- Эта функция использует UDP-подобную розетку (т.е. network_socket_udp). Она может также работать с другими типами розеток, но это не гарантировано.
- Функция принимает ID сети Socket для подключения через URL и порт для использования.
- Отправленные данные никоим образом не оформлены на GameMaker, и приемные устройства получат пакеты в том виде, в каком они были отправлены.
- UDP "не имеет связи" в том смысле, что вы не делаете подключения, вы просто отправляете пакет непосредственно на IP, и сервер получает входные данные с IP-адреса и должен иметь дело с ним "как есть".

[Карточка темы](../Темы/Networking.md#p-18ca3136bc6f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_send_udp_raw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_send_udp_raw.htm)

## network_set_config

`network_set_config(config_value, value1, [value2])` → `String`

**Статус** — Pure=`false`.

С помощью функции можно установить различные конфигурации сети.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `config_value` | `Constant.NetworkConfig` | Обязательный | Константа для установки (см. таблицу в верхней части этой страницы). |
| `value1` | `Any` | Обязательный | Постановка значения конфег. |
| `value2` | `Any` | Необязательный | Постановка значения конфег. |

Подсказка имён компилятора — `network_set_config(parameter, value1, [value2])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set different network configurations.

`config_value` — The config constant to set (refer to the table at the top of this page).

`value1` — The setting of the config value.

`value2` — The setting of the config value.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать, когда она используется в проекте, осуществляемом по целевому показателю HTML5.
- Эти конфигурации приводятся как константы, и настройка будет зависеть от выбранной нами константы.
- Первый вариант (network_config_connect_timeout) просто устанавливает время для подключения к серверу, но не меняет поведение подключения, кроме времени ожидания.

[Карточка темы](../Темы/Networking.md#p-6a42509313fa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_set_config.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_set_config.htm)

## network_set_timeout

`network_set_timeout(socket, read_timeout, write_timeout)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить время для чтения и записи данных на сервер/с сервера через данное розетку. Обратите внимание, что время выключения не генерирует никакого типа события, поэтому вам нужно будет самостоятельно справляться с тайм-аутами с помощью охранной сигнализации (например).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `socket` | `Id.Socket` | Обязательный | Идентификатор розетки, которую нужно использовать. |
| `read_timeout` | `Real` | Обязательный | Миллисекунды, в которых передача с сервера будет отключаться. |
| `write_timeout` | `Real` | Обязательный | Миллисекунды, в которых передача на сервер будет отключаться. |

Подсказка имён компилятора — `network_set_timeout(socket, read, write)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the timeout for reading and writing data to/from a server through the given socket. Note that the timeout does not generate any type of event, so you will need to deal with timeouts yourself using alarms (for example).

`socket` — The id of the socket to use.

`read_timeout` — The milliseconds in which a transfer from a server will timeout.

`write_timeout` — The milliseconds in which a transfer to a server will timeout.

</details>

[Карточка темы](../Темы/Networking.md#p-ca124c6107cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Networking/network_set_timeout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Networking/network_set_timeout.htm)
