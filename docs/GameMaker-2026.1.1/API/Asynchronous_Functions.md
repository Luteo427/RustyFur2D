# Asynchronous Functions

[Алфавитный указатель](../Функции.md)

## cloud_file_save

`cloud_file_save(string, description)` → `Real`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция отдаст файл выбранной облачной службе для хранения. Функция возвращает уникальное значение идентификатора, которое затем должно использоваться в соответствующем асинхронном событии для идентификации карты DS, которая возвращается как "отзов" из облачной службы. Файл должен содержать всю информацию, которую вы должны сохранить для вашей игры, поскольку вы можете хранить только один «blob» в облаке, и выполнение этой функции снова перезапишет любые ранее хранившиеся значения (как будет использоваться функция cloud_string_save(). Описание должно представлять собой короткую строку информации, описывающей экономию, например: "уровень 2, этап 2".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Файл, который будет загружен (как строки). |
| `description` | `String` | Обязательный | Краткое описание хранящихся данных. |

Подсказка имён компилятора — `cloud_file_save(filename, description)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will commit a file to the chosen cloud service for storage. The function will return a unique id value that should then be used in the appropriate asynchronous event to identify the DS map that is returned as a "call back" from the cloud service. The file should contain all the information that you need to save for your game as you can only store one single "data blob" to the cloud, and running this function again will overwrite any previously stored values (as will using the cloud_string_save() function). The description should be a short string of information that describes the save, e.g.: "Level2, Stage2".

`string` — The file to be uploaded (as a string).

`description` — A brief description of the data being stored.

</details>

**Особенности применения**

- Дополнительную информацию о возвращенных асинхронных данных см. в функции cloud_synchronise().

[Карточка темы](../Темы/Asynchronous_Functions.md#p-7722353d9b43) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_file_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_file_save.htm)

## cloud_string_save

`cloud_string_save(string, description)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Данная функция отдаст струну выбранной облачной службе для хранения. Функция возвращает уникальное значение идентификатора, которое затем должно использоваться в соответствующем асинхронном событии для идентификации карты DS, которая возвращается как "отзов" из облачной службы. Строка должна содержать всю информацию, которую нужно сохранить для игры, поскольку вы можете хранить только один «blob» в облаке, и выполнение этой функции снова перезапишет любые ранее хранившиеся значения (как будет использоваться функция cloud_file_save(). Описание должно представлять собой короткую строку информации, описывающей экономию, например: "уровень 2, этап 2".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка данных, которую нужно загрузить. |
| `description` | `String` | Обязательный | Краткое описание хранящихся данных. |

Подсказка имён компилятора — `cloud_string_save(data, description)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will commit a string to the chosen cloud service for storage. The function will return a unique id value that should then be used in the appropriate asynchronous event to identify the DS map that is returned as a "call back" from the cloud service. The string should contain all the information that you need to save for your game as you can only store one single "data blob" to the cloud, and running this function again will overwrite any previously stored values (as will using the cloud_file_save() function). The description should be a short string of information that describes the save, e.g.: "Level2, Stage2".

`string` — The data string to be uploaded.

`description` — A brief description of the data being stored.

</details>

**Особенности применения**

- Дополнительную информацию о возвращенных асинхронных данных см. в функции cloud_synchronise().

[Карточка темы](../Темы/Asynchronous_Functions.md#p-7fae19c648ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_string_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_string_save.htm)

## cloud_synchronise

`cloud_synchronise()` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция обычно будет включена в начале новой игры и используется для извлечения текущего состояния облачной службы в начале игры. Функция возвращает уникальное значение идентификатора, которое затем будет использовано в Asynchroonous Cloud Avention для извлечения соответствующей информации с созданной карты DS.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function would normally be called at the start of a new game and is used to retrieve the current status of the cloud service at game start up. The function returns a unique id value which would then be used in the Asynchronous Cloud Event to retrieve the relevant information from the DS map that is created.

</details>

**Особенности применения**

- Эта функция будет посылать в облако данные, которые затем будут приводить к соответствующему асинхронному событию.
- Точное значение возвращенной записи с карты "статуса" разъясняется в следующей таблице:
- Эта функция будет названа в случае, например, Game Start Action или в объекте, который будет размещен в первой комнате вашей игры, при том, что идея заключается в том, чтобы проверить текущий блёк данных с облачного сервера, чтобы узнать, есть ли он в текущей ситуации или нет.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-53b0c4002756) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_synchronise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_synchronise.htm)

## get_integer_async

`get_integer_async(string, default)` → `Real`

**Статус** — Pure=`true`.

Эта функция открывает окно и отображает сообщение, а также пространство для пользователя для ввода значения. Это асинхронная функция, которая вызывает асинхронное событие с информацией события, содержащейся в переменной async_load.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Сообщение, которое должно быть показано в диалоге. |
| `default` | `Real` | Обязательный | По умолчанию. |

Подсказка имён компилятора — `get_integer_async(str,def)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a window and displays a message as well as a space for the user to input a value. This is an asynchronous function that triggers an asynchronous Dialog event with the event's information held in the variable async_load.

`string` — The message to show in the dialog.

`default` — The default value.

</details>

**Особенности применения**

- Эта функция не асинхронна на GX.games; она заморозит игру, пока диалог открыт.
- Эта функция предназначена только для отладки и тестирования, и не должна использоваться в отпущенных играх. Для этой цели вам следует создать отдельный интерфейс пользователя для получения информации от игроков, чтобы вы могли полностью контролировать то, как диалоги выглядят и ведут себя.
- Это асинхронная функция, и как таковая GameMaker не блокирует устройство, которое работает в ожидании ответа, а скорее продолжает вести события, как обычно.
- Эта карта будет содержать следующие три ключа:
- Например, мыши нажимают на объект, который показывает сообщение, следующим кодом:

[Карточка темы](../Темы/Asynchronous_Functions.md#p-2adcbc9ba4e1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_integer_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_integer_async.htm)

## get_login_async

`get_login_async(username, password)` → `Real`

**Статус** — Pure=`false`.

Эта функция открывает окно, которое просит пользователя ввести имя пользователя и пароль. Это асинхронная функция, которая вызывает асинхронное событие с информацией события, содержащейся в переменной async_load.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `username` | `String` | Обязательный | Имя пользователя по умолчанию |
| `password` | `String` | Обязательный | Пароль по умолчанию |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a window that asks the user to input a username and password. This is an asynchronous function that triggers an asynchronous Dialog event with the event's information held in the variable async_load.

`username` — The default user name

`password` — The default password

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не поддерживается на целевом показателе GX.games.
- Эта функция предназначена только для отладки и тестирования, и не должна использоваться в отпущенных играх. Для этой цели вам следует создать отдельный интерфейс пользователя для получения информации от игроков, чтобы вы могли полностью контролировать то, как диалоги выглядят и ведут себя.
- ДАВЛЕНИЕ ДАВЛЕНИЕ ТАБЛИЦА ТАБЛИЦА ТАБЛИЦА ТАБЛИЦА ДО ЕГО ПРАКТИКИ, например, сохранение его на диске, отправка его через сеть...
- Это асинхронная функция, и как таковая GameMaker не блокирует устройство, на котором он работает в ожидании ответа, а скорее продолжает вести события, как обычно.
- Эта карта будет содержать ключи "id", "status", "name" и "password", а пользователь будет храниться в "фамилиях пользователя" и "паролье".
- Эта функция возвращает индексный номер активированного события асинка, который затем можно проверить в соответствующем случае, чтобы вы могли "нацелить" конкретные данные на случай, если вы ожидаете, что активируется более одного события асинка (возможно, от какой-либо другой функции).

[Карточка темы](../Темы/Asynchronous_Functions.md#p-b781cb4465ac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_login_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_login_async.htm)

## get_string_async

`get_string_async(string, default)` → `Real`

**Статус** — Pure=`true`.

Эта функция открывает окно и отображает сообщение, а также пространство для пользователя для ввода строки. Это асинхронная функция, которая вызывает асинхронное событие с информацией события, содержащейся в переменной async_load.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Сообщение, которое должно быть показано в диалоге. |
| `default` | `String` | Обязательный | По умолчанию. |

Подсказка имён компилятора — `get_string_async(str,def)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a window and displays a message as well as a space for the user to input a string. This is an asynchronous function that triggers an asynchronous Dialog event with the event's information held in the variable async_load.

`string` — The message to show in the dialog.

`default` — The default string.

</details>

**Особенности применения**

- Эта функция не асинхронна на GX.games; она заморозит игру, пока диалог открыт.
- Эта функция предназначена только для отладки и тестирования, и не должна использоваться в отпущенных играх. Для этой цели вам следует создать отдельный интерфейс пользователя для получения информации от игроков, чтобы вы могли полностью контролировать то, как диалоги выглядят и ведут себя.
- Это асинхронная функция, и как таковая GameMaker не блокирует устройство, на котором он работает в ожидании ответа, а скорее продолжает вести события, как обычно.
- Эта карта будет содержать следующие три ключа:
- Например, мыши нажимают на объект, который показывает сообщение, следующим кодом:

[Карточка темы](../Темы/Asynchronous_Functions.md#p-2aa688a7e90f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_string_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_string_async.htm)

## http_get

`http_get(url)` → `Real`

**Статус** — Pure=`false`.

Эта функция направляет запрос GET на указанный адрес для извлечения информации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Адрес сервера, который вы хотите получить от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sends a GET request to the specified URL in order to retrieve information.

`url` — The web address of the server that you wish to get information from

</details>

**Особенности применения**

- Вы должны знать, что благодаря защите XSS в браузерах запросы на ресурсы и попытки их загрузки из различных областей заблокированы и могут, как представляется, привести к пустым результатам. Более подробную информацию см. в разделе, посвященном междоменным вопросам.
- Общая структура карты ДС будет следующей: "статус": в случае ошибки поддерживается значение менее 0, в случае полной загрузки и в момент загрузки данных - 1. "Ид": Идентификатор, который был возвращен с команды. Если вы отключаете серию запросов http_*, то вам нужно знать, на какую из них вы получаете ответ, и поэтому вы используете это значение для сравнения с значением, которое вы храните с первоначального вызова функции. "url": полный URL, который вы просили. "ContentLength": Это размер файла, который, по словам веб-сервера, вы должны ожидать получения (может быть -1, если сервер не возвратит эти данные). "Разрядная бумага": размер данных, которые уже были загружены.
- Это асинхронная функция, так что GameMaker не будет блокироваться в ожидании ответа, но будет продолжать работать, если он не получит обратное сообщение.
- Эта функция будет генерировать несколько "забвение", которые будут подниматься любыми событиями HTTP.
- Функция http_get может быть вызвана из любого события, и так как она асинхронна, звонок может быть почти мгновенным или может занять несколько секунд.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-ba84b3344f2a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get.htm)

## http_get_connect_timeout

`http_get_connect_timeout()` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает значение времени подключения в миллисекундах, используемое для запросов HTTP.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the connection timeout value in milliseconds used for HTTP requests.

</details>

**Особенности применения**

- Значение времени ожидания по умолчанию составляет 60 000 мс, т.е. 1 минуту.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-68d2042567ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_connect_timeout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_connect_timeout.htm)

## http_get_file

`http_get_file(url, local_target)` → `Real`

**Статус** — Pure=`false`.

Эта функция соединяется с указанным URL для извлечения информации в виде файла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Адрес сервера, который вы хотите получить от |
| `local_target` | `String` | Обязательный | Местный маршрут хранения для сохранения файла |

Подсказка имён компилятора — `http_get_file(url, dest)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function connects to the specified URL in order to retrieve information in the form of a file.

`url` — The web address of the server that you wish to get file from

`local_target` — The local storage path to save the file to

</details>

**Особенности применения**

- Вы должны знать, что благодаря защите XSS в браузерах запросы на ресурсы и попытки их загрузки из различных областей заблокированы и могут, как представляется, привести к пустым результатам. Более подробную информацию см. в разделе, посвященном междоменным вопросам.
- Общая структура карты ДС будет следующей: "статус": в случае ошибки поддерживается значение менее 0, в случае полной загрузки и в момент загрузки данных - 1. "Ид": Идентификатор, который был возвращен с команды. Если вы отключаете серию запросов http_*, то вам нужно знать, на какую из них вы получаете ответ, и поэтому вы используете это значение для сравнения с значением, которое вы храните с первоначального вызова функции. "url": полный URL, который вы просили. "ContentLength": Это размер файла, который, по словам веб-сервера, вы должны ожидать получения (может быть -1, если сервер не возвратит эти данные). "Разрядная бумага": размер данных, которые уже были загружены.
- Поскольку это асинхронная функция, GameMaker не будет блокироваться в ожидании ответа, но будет продолжать работать, если он не получит обратное сообщение.
- Это событие генерирует "отзыв", который поднимается любыми событиями HTTP, и в этом случае он создает DS Карту (которая более известна как "диктовка"), которая является исключительной для этого события и хранится в специальной переменной async_load.
- Функция http_get_file может быть вызвана из любого события, и так как она асинхронна, ответный звонок может быть почти мгновенным или может занять несколько секунд.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-56a15f6f7a2c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_file.htm)

## http_get_request_crossorigin

`http_get_request_crossorigin()` → `String`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения набора межродового типа для игр HTML5 и будет возвращать строки (на всех остальных платформах пустая строка " будет возвращена).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the cross-origin type set for HTML5 games and will return a string (on all other platforms an empty string "" will be returned).

</details>

[Карточка темы](../Темы/Asynchronous_Functions.md#p-5482bb157953) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_request_crossorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_request_crossorigin.htm)

## http_post_string

`http_post_string(url, string)` → `Real`

**Статус** — Pure=`true`.

Эта функция помещается струна с помощью метода HTTP POST.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Адрес сервера, который вы хотите получить от |
| `string` | `String` | Обязательный | Строка, которую вы хотите отправить на указанный URL |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function posts a string using the HTTP POST method.

`url` — The web address of the server that you wish to get information from

`string` — The string you wish to send to the specified URL

</details>

**Особенности применения**

- Вы должны знать, что благодаря защите XSS в браузерах запросы на ресурсы и попытки их загрузки из различных областей заблокированы и могут, как представляется, привести к пустым результатам. Более подробную информацию см. в разделе, посвященном междоменным вопросам.
- Общая структура карты ДС будет следующей: "статус": в случае ошибки поддерживается значение менее 0, в случае полной загрузки и в момент загрузки данных - 1. "Ид": Идентификатор, который был возвращен с команды. Если вы отключаете серию запросов http_*, то вам нужно знать, на какую из них вы получаете ответ, и поэтому вы используете это значение для сравнения с значением, которое вы храните с первоначального вызова функции. "url": полный URL, который вы просили. "ContentLength": Это размер файла, который, по словам веб-сервера, вы должны ожидать получения (может быть -1, если сервер не возвратит эти данные). "Разрядная бумага": размер данных, которые уже были загружены.
- В вычислительной системе запрос по почте используется в тех случаях, когда клиенту необходимо направлять данные на сервер в рамках запроса поиска, например при загрузке файла или представлении заполненного бланка, и то же самое можно сказать о true функции в GameMaker году.
- Это событие генерирует "отзыв", который поднимается любыми событиями HTTP, и в этом случае он создает DS Карту (которая более известна как "диктовка"), которая является исключительной для этого события и хранится в специальной переменной async_load.
- Функция http_post_string может быть вызвана из любого события, и так как она асинхронна, ответный звонок может быть почти мгновенным или может занять несколько секунд.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-bdae1c5c6b79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_post_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_post_string.htm)

## http_request

`http_request(url, method, header_map, body)` → `Real`

**Статус** — Pure=`false`.

Эта функция создает общий запрос HTTP и посылает его.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Адрес сервера, который вы хотите получить от |
| `method` | `String` | Обязательный | Метод запроса (обычно "POST" или "GET", но все методы поддерживаются) |
| `header_map` | `Id.DsMap` | Обязательный | Карта DS с требуемыми заголовками |
| `body` | `Real,String,Id.Buffer` | Обязательный | Данные, подлежащие передаче после заголовков (может представлять собой двоичный идентификатор буфера) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a generic HTTP request and sends it.

`url` — The web address of the server that you wish to get information from

`method` — The request method (normally "POST" or "GET", but all methods are supported)

`header_map` — A DS map with the required header fields

`body` — The data to be transmitted following the headers (can be a binary buffer handle)

</details>

**Особенности применения**

- Вы должны знать, что благодаря защите XSS в браузерах запросы на ресурсы и попытки их загрузки из различных областей заблокированы и могут, как представляется, привести к пустым результатам. Более подробную информацию см. в разделе, посвященном междоменным вопросам.
- Общая структура карты ДС будет следующей: "статус": в случае ошибки поддерживается значение менее 0, в случае полной загрузки и в момент загрузки данных - 1. "Ид": Идентификатор, который был возвращен с команды. Если вы отключаете серию запросов http_*, то вам нужно знать, на какую из них вы получаете ответ, и поэтому вы используете это значение для сравнения с значением, которое вы храните с первоначального вызова функции. "url": полный URL, который вы просили. "ContentLength": Это размер файла, который, по словам веб-сервера, вы должны ожидать получения (может быть -1, если сервер не возвратит эти данные). "Разрядная бумага": размер данных, которые уже были загружены.
- Запрос HTTP может использоваться для многих вещей, например, аутентификации через заголовки HTTP, если вы используете RESTFul API.
- Функция возвращает идентификатор запроса Async, который может быть использован для идентификации обратного звонка, как описано ниже.
- Эта функция будет генерировать "отзывы", которые будут сниматься в любом Async HTTP события, и в этом случае она создаст DS Карту, которая является исключительной для этого события и хранится в специальной переменной async_load.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-c852d58a39c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_request.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_request.htm)

## http_set_connect_timeout

`http_set_connect_timeout(connect_timeout_ms)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает время подключения, используемое для запросов HTTP. Любые запросы, сделанные после вызова к этой функции, будут использовать это время.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `connect_timeout_ms` | `Real` | Обязательный | Временное отключение связи (в миллисекундах) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the connection timeout used for HTTP requests. Any requests made after a call to this function will use this timeout.

`connect_timeout_ms` — The connect timeout (in milliseconds)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это значение является лишь руководящим принципом, и заявки могут отсчитываться раньше или позднее в зависимости от условий сети и операционной системы.
- Когда связь будет установлена, будет спущена асинк HTTP.
- Значение времени ожидания по умолчанию составляет 60 000 мс, т.е. 1 минуту.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-66662677e974) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_connect_timeout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_connect_timeout.htm)

## http_set_request_crossorigin

`http_set_request_crossorigin(origin_type)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить тип поперечного происхождения для использования при загрузке изображений из файла (используя sprite_add()) или отправке заказных запросов HTTP на серверы (например, с использованием http_post_string()). Функция предназначена исключительно для платформы HTML5.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `origin_type` | `String` | Обязательный | Тип перекрестного происхождения, используемый для |

Подсказка имён компилятора — `http_set_request_crossorigin(crossorigin_type)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the cross-origin type to use when loading images from a file (using sprite_add()), or sending custom HTTP requests to servers (e.g. using http_post_string()). The function is exclusively for the HTML5 platform.

`origin_type` — The cross origin type to use

</details>

**Особенности применения**

- Когда вы настраиваетесь на "пользователи-полномочия", вам больше не нужно давать абсолютный путь к загрузке изображения, а вместо этого дать относительный путь (как показано в примере ниже).
- По умолчанию тип поперечного происхождения установлен на "анонимный".

[Карточка темы](../Темы/Asynchronous_Functions.md#p-2b93f778fddb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_request_crossorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_request_crossorigin.htm)

## shop_leave_rating

`shop_leave_rating(text, yes_string, no_string, url)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция открывает диалог, зависящий от OS, где вы можете попросить пользователя записать рейтинг или комментарий к конкретной странице. Вы можете определить текст, который будет показан в диалоге, а также текст, который вы хотите указать на двух кнопках и URL, где должен быть размещен комментарий.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text` | `String` | Обязательный | Текст, который появляется в диалоге. |
| `yes_string` | `String` | Обязательный | Текст, который появляется на кнопке "да". |
| `no_string` | `String` | Обязательный | Текст, который появляется на кнопке "нет". |
| `url` | `String` | Обязательный | Полный URL, где должен быть отправлен комментарий. |

Подсказка имён компилятора — `shop_leave_rating(text_string,yes_string,no_string,url)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens up an OS dependent dialog where you can ask the user to post a rating or comment to a particular page. You can define the text that is to appear in the dialogue, as well as the text you wish to appear on the two buttons and the URL where the comment has to be posted.

`text` — Text that appears on the dialog.

`yes_string` — Text that appears on the "yes" button.

`no_string` — Text that appears on the "no" button.

`url` — The full URL where the comment has to be sent.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена только для целей Android и iOS.
- ВАЖНИЙ ВО ВРЕМЯ НА ИОС, при использовании TestFlight, в разработке будет отображаться скорость, но вы не сможете ничего сделать. Как только ваше приложение будет в Store App, эта кнопка активируется и пользователь получает возможность написать обзор или оставить рейтинг.

[Карточка темы](../Темы/Asynchronous_Functions.md#p-d814b9a53a11) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/shop_leave_rating.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/shop_leave_rating.htm)

## show_message_async

`show_message_async(string)` → `Real`

**Статус** — Pure=`false`.

Эта функция открывает окно и отображает сообщение, которое вы определяете в функции пользователю. Это асинхронная функция, которая вызывает асинхронное событие с информацией события, содержащейся в переменной async_load.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `Any` | Обязательный | Сообщение, которое должно показать пользователю. |

Подсказка имён компилятора — `show_message_async(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a window and displays the message you define in the function to the user.This is an asynchronous function that triggers an asynchronous Dialog event with the event's information held in the variable async_load.

`string` — The message to show to the user.

</details>

**Особенности применения**

- Эта функция не асинхронна на GX.games; она заморозит игру, пока диалог открыт.
- Эта функция предназначена только для отладки и тестирования, и не должна использоваться в отпущенных играх. Для этой цели вам следует создать отдельный интерфейс пользователя для получения информации от игроков, чтобы вы могли полностью контролировать то, как диалоги выглядят и ведут себя.
- Это асинхронная функция, и как таковая GameMaker не блокирует устройство, на котором он работает в ожидании ответа, а скорее продолжает вести события, как обычно.
- Эта карта будет содержать два ключа "id" и "status", причем "id" будет значением, которое было возвращено функцией, когда она была названа, и "статус" будет либо true для нажатой кнопки Окей, либо false, если сообщение было отменено (если оно было доступно, так как не все целевые платформы позволяют отменить диалоги).
- Например, мыши нажимают на объект, который показывает сообщение, следующим кодом:

[Карточка темы](../Темы/Asynchronous_Functions.md#p-5e36b00d6293) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_message_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_message_async.htm)

## show_question_async

`show_question_async(string)` → `Real`

**Статус** — Pure=`false`.

Эта функция открывает окно и отображает вопрос, который вы определяете в функции пользователю. Это асинхронная функция, которая вызывает асинхронное событие с информацией события, содержащейся в переменной async_load.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Вопрос, который следует задать пользователю. |

Подсказка имён компилятора — `show_question_async(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function opens a window and displays the question you define in the function to the user.This is an asynchronous function that triggers an asynchronous Dialog event with the event's information held in the variable async_load.

`string` — The question to ask to the user.

</details>

**Особенности применения**

- Эта функция не асинхронна на GX.games; она заморозит игру, пока диалог открыт.
- Эта функция предназначена только для отладки и тестирования, и не должна использоваться в отпущенных играх. Для этой цели вам следует создать отдельный интерфейс пользователя для получения информации от игроков, чтобы вы могли полностью контролировать то, как диалоги выглядят и ведут себя.
- Это асинхронная функция, и как таковая GameMaker не блокирует устройство, на котором он работает в ожидании ответа, а скорее продолжает вести события, как обычно.
- Эта карта будет содержать два ключа: "id" и "status". "id" - это значение, которое было возвращено функцией, когда она была названа, в то время как "статус" будет либо true, либо false для да и No соответственно.
- Например, мыши нажимают на объект, который показывает сообщение, следующим кодом:

[Карточка темы](../Темы/Asynchronous_Functions.md#p-133fd19741ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_question_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_question_async.htm)
