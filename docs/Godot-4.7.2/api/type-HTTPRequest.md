# HTTPRequest

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/HTTPRequest.xml)

Узел с возможностью отправки HTTP(S)-запросов.

Узел с возможностью отправки HTTP-запросов. Использует [HTTPClient](type-HTTPClient.md) для внутренних целей.
Может использоваться для выполнения HTTP-запросов, т. е. загрузки или выгрузки файлов или веб-контента через HTTP.
**Предупреждение:** Ознакомьтесь с примечаниями и предупреждениями по [HTTPClient](type-HTTPClient.md) относительно ограничений, особенно касающихся безопасности TLS.
**Примечание:** При экспорте на Android убедитесь, что в настройках экспорта Android включено разрешение `INTERNET` перед экспортом проекта или использованием развертывания в один клик. В противном случае Android будет блокировать любые сетевые соединения.
**Пример:** Обратиться к REST API и вывести одно из возвращенных им полей:



```gdscript
func _ready():
	# Создайте узел HTTP-запроса и подключите его сигнал завершения.
	var http_request = HTTPRequest.new()
	add_child(http_request)
	http_request.request_completed.connect(self._http_request_completed)

	# Выполните GET-запрос. URL-адрес ниже возвращает JSON на момент написания статьи.
	var error = http_request.request("https://httpbin.org/get")
	if error != OK:
		push_error("An error occurred in the HTTP request.")

	# Выполните POST-запрос. URL-адрес ниже возвращает JSON на момент написания статьи.
	# Примечание: не отправляйте одновременные запросы с использованием одного узла HTTPRequest.
	# Фрагмент ниже предоставлен только для справки.
	var body = JSON.new().stringify({"name": "Godette"})
	error = http_request.request("https://httpbin.org/post", [], HTTPClient.METHOD_POST, body)
	if error != OK:
		push_error("An error occurred in the HTTP request.")

# Вызывается после завершения HTTP-запроса.
func _http_request_completed(result, response_code, headers, body):
	var json = JSON.new()
	json.parse(body.get_string_from_utf8())
	var response = json.get_data()

	# Выведет строку пользовательского агента, используемую узлом HTTPRequest (распознанную httpbin.org).
	print(response.headers["User-Agent"])
```




```csharp
public override void _Ready()
{
	// Создайте узел HTTP-запроса и подключите его сигнал завершения.
	var httpRequest = new HttpRequest();
	AddChild(httpRequest);
	httpRequest.RequestCompleted += HttpRequestCompleted;

	// Выполните GET-запрос. URL-адрес ниже возвращает JSON на момент написания статьи.
	Error error = httpRequest.Request("https://httpbin.org/get");
	if (error != Error.Ok)
	{
		GD.PushError("An error occurred in the HTTP request.");
	}

	// Выполните POST-запрос. URL-адрес ниже возвращает JSON на момент написания статьи.
	// Примечание: не отправляйте одновременные запросы с использованием одного узла HTTPRequest.
	// Фрагмент ниже предоставлен только для справки.
	string body = new Json().Stringify(new Godot.Collections.Dictionary
	{
		{ "name", "Godette" }
	});
	error = httpRequest.Request("https://httpbin.org/post", null, HttpClient.Method.Post, body);
	if (error != Error.Ok)
	{
		GD.PushError("An error occurred in the HTTP request.");
	}
}

// Вызывается после завершения HTTP-запроса.
private void HttpRequestCompleted(long result, long responseCode, string[] headers, byte[] body)
{
	var json = new Json();
	json.Parse(body.GetStringFromUtf8());
	var response = json.GetData().AsGodotDictionary();

	// Выведет строку пользовательского агента, используемую узлом HTTPRequest (распознанную httpbin.org).
	GD.Print((response["headers"].AsGodotDictionary())["User-Agent"]);
}
```



**Пример:** Загрузите изображение с помощью [HTTPRequest](type-HTTPRequest.md) и отобразите его:



```gdscript
func _ready():
	# Создайте узел HTTP-запроса и подключите его сигнал завершения.
	var http_request = HTTPRequest.new()
	add_child(http_request)
	http_request.request_completed.connect(self._http_request_completed)

	# Выполните HTTP-запрос. URL-адрес ниже возвращает изображение в формате PNG (на момент написания статьи).
	var error = http_request.request("https://placehold.co/512.png")
	if error != OK:
		push_error("An error occurred in the HTTP request.")

# Вызывается после завершения HTTP-запроса.
func _http_request_completed(result, response_code, headers, body):
	if result != HTTPRequest.RESULT_SUCCESS:
		push_error("Image couldn't be downloaded. Try a different image.")

	var image = Image.new()
	var error = image.load_png_from_buffer(body)
	if error != OK:
		push_error("Couldn't load the image.")

	var texture = ImageTexture.create_from_image(image)

	# Отобразите изображение в узле TextureRect.
	var texture_rect = TextureRect.new()
	add_child(texture_rect)
	texture_rect.texture = texture
```




```csharp
public override void _Ready()
{
	// Создайте узел HTTP-запроса и подключите его сигнал завершения.
	var httpRequest = new HttpRequest();
	AddChild(httpRequest);
	httpRequest.RequestCompleted += HttpRequestCompleted;

	// Выполните HTTP-запрос. URL-адрес ниже возвращает изображение в формате PNG (на момент написания статьи).
	Error error = httpRequest.Request("https://placehold.co/512.png");
	if (error != Error.Ok)
	{
		GD.PushError("An error occurred in the HTTP request.");
	}
}

// Вызывается после завершения HTTP-запроса.
private void HttpRequestCompleted(long result, long responseCode, string[] headers, byte[] body)
{
	if (result != (long)HttpRequest.Result.Success)
	{
		GD.PushError("Image couldn't be downloaded. Try a different image.");
	}
	var image = new Image();
	Error error = image.LoadPngFromBuffer(body);
	if (error != Error.Ok)
	{
		GD.PushError("Couldn't load the image.");
	}

	var texture = ImageTexture.CreateFromImage(image);

	// Отобразите изображение в узле TextureRect.
	var textureRect = new TextureRect();
	AddChild(textureRect);
	textureRect.Texture = texture;
}
```



**Примечание:** Узлы [HTTPRequest](type-HTTPRequest.md) автоматически распаковывают тела ответов. Заголовок `Accept-Encoding` будет автоматически добавлен к каждому вашему запросу, если он ещё не указан. Любой ответ с заголовком `Content-Encoding: gzip` будет автоматически распакован и доставлен вам в виде несжатых байтов.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Making HTTP requests](../manual/tutorials/networking/http_request_class.html)
- [TLS certificates](../manual/tutorials/networking/ssl_certificates.html)

## Методы

<a id="entry-f256d46cba6a15"></a>

### `cancel_request() → void`

[http_request.cpp, строка 192](../source/scene/2bb8577b884a08.html#f7)

Отменяет текущий запрос.

<a id="entry-05de0a4b68d799"></a>

### `get_body_size() → int`

[http_request.cpp, строка 634](../source/scene/2bb8577b884a08.html#f31)

Модификаторы `const`

Возвращает длину тела запроса.
**Примечание:** Некоторые веб-серверы могут не отправлять длину тела. В этом случае возвращаемое значение будет `-1`. При использовании кодирования передачи по частям длина тела также будет `-1`.

<a id="entry-848421cfec109b"></a>

### `get_downloaded_bytes() → int`

[http_request.cpp, строка 630](../source/scene/2bb8577b884a08.html#f30)

Модификаторы `const`

Возвращает количество байтов, загруженных по этому HTTP-запросу.

<a id="entry-8b0c317cb3de65"></a>

### `get_http_client_status() → int`

[http_request.cpp, строка 618](../source/scene/2bb8577b884a08.html#f27)

Модификаторы `const`

Перечисление результата `HTTPClient.Status`

Возвращает текущий статус базового [HTTPClient](type-HTTPClient.md).

<a id="entry-e0232b758f7eb7"></a>

### `request(url: String, custom_headers: PackedStringArray = PackedStringArray(), method: int = 0, request_data: String = "") → int`

[http_request.cpp, строка 109](../source/scene/2bb8577b884a08.html#f4)

Перечисление результата `Error`

Аргумент `method` · Перечисление `HTTPClient.Method`

Создает запрос на базовом [HTTPClient](type-HTTPClient.md). Если ошибок конфигурации нет, он пытается подключиться с помощью `HTTPClient.connect_to_host` и передает параметры в `HTTPClient.request`.
Возвращает `OK`, если запрос успешно создан. (Не подразумевает, что сервер ответил), `ERR_UNCONFIGURED`, если нет в дереве, `ERR_BUSY`, если все еще обрабатывается предыдущий запрос, `ERR_INVALID_PARAMETER`, если заданная строка не является допустимым форматом URL, или `ERR_CANT_CONNECT`, если поток не используется и [HTTPClient](type-HTTPClient.md) не может подключиться к хосту.
**Примечание:** Когда `method` — `HTTPClient.METHOD_GET`, полезная нагрузка, отправленная через `request_data`, может быть проигнорирована сервером или даже привести к отклонению запроса сервером (подробнее см. в [RFC 7231, раздел 4.3.1](https://datatracker.ietf.org/doc/html/rfc7231#section-4.3.1)). В качестве обходного пути вы можете отправить данные в виде строки запроса в URL (см. пример в `String.uri_encode`).
**Примечание:** Рекомендуется использовать транспортное шифрование (TLS) и избегать отправки конфиденциальной информации (например, учетных данных для входа) в параметрах URL HTTP GET. Рассмотрите возможность использования запросов HTTP POST или заголовков HTTP для такой информации.

<a id="entry-59783c332c6e70"></a>

### `request_raw(url: String, custom_headers: PackedStringArray = PackedStringArray(), method: int = 0, request_data_raw: PackedByteArray = PackedByteArray()) → int`

[http_request.cpp, строка 124](../source/scene/2bb8577b884a08.html#f5)

Перечисление результата `Error`

Аргумент `method` · Перечисление `HTTPClient.Method`

Создает запрос на базовом [HTTPClient](type-HTTPClient.md), используя необработанный массив байтов для тела запроса. Если ошибок конфигурации нет, он пытается подключиться с помощью `HTTPClient.connect_to_host` и передает параметры в `HTTPClient.request`. 
Возвращает `OK`, если запрос успешно создан. (Не подразумевает, что сервер ответил), `ERR_UNCONFIGURED`, если нет в дереве, `ERR_BUSY`, если все еще обрабатывается предыдущий запрос, `ERR_INVALID_PARAMETER`, если заданная строка не является допустимым форматом URL, или `ERR_CANT_CONNECT`, если поток не используется и [HTTPClient](type-HTTPClient.md) не может подключиться к хосту.

<a id="entry-dac7dd723ede36"></a>

### `set_http_proxy(host: String, port: int) → void`

[http_request.cpp, строка 638](../source/scene/2bb8577b884a08.html#f32)

Устанавливает прокси-сервер для HTTP-запросов.
Прокси-сервер не установлен, если `host` пуст или `port` равен -1.

<a id="entry-6ae091d9d26efc"></a>

### `set_https_proxy(host: String, port: int) → void`

[http_request.cpp, строка 642](../source/scene/2bb8577b884a08.html#f33)

Устанавливает прокси-сервер для HTTPS-запросов.
Прокси-сервер не установлен, если `host` пуст или `port` равен -1.

<a id="entry-5caa03cd4cc89b"></a>

### `set_tls_options(client_options: TLSOptions) → void`

[http_request.cpp, строка 660](../source/scene/2bb8577b884a08.html#f37)

Устанавливает [TLSOptions](type-TLSOptions.md), которые будут использоваться при подключении к HTTPS-серверу. См. `TLSOptions.client`.

## Свойства

<a id="entry-387b5d59e9f3c5"></a>

### `accept_gzip`

Тип `bool` · Запись `set_accept_gzip` · Чтение `is_accepting_gzip` · По умолчанию `true`

Если `true`, этот заголовок будет добавлен к каждому запросу: `Accept-Encoding: gzip, deflate`, сообщая серверам, что сжимать тела ответов можно.
Любое тело ответа, объявляющее `Content-Encoding` либо `gzip`, либо `deflate`, будет автоматически распаковано, а несжатые байты будут доставлены через `request_completed`.
Если пользователь указал свой собственный заголовок `Accept-Encoding`, то заголовок не будет добавлен независимо от `accept_gzip`.
Если `false`, заголовок не будет добавлен, и распаковка тел ответов не будет выполнена. Необработанные байты тела ответа будут возвращены через `request_completed`.

<a id="entry-849e7f9655aaa0"></a>

### `body_size_limit`

Тип `int` · Запись `set_body_size_limit` · Чтение `get_body_size_limit` · По умолчанию `-1`

Максимально допустимый размер для тел ответов. Если тело ответа сжато, это будет использоваться как максимально допустимый размер для распакованного тела.

<a id="entry-956fbf181482d7"></a>

### `download_chunk_size`

Тип `int` · Запись `set_download_chunk_size` · Чтение `get_download_chunk_size` · По умолчанию `65536`

Размер используемого буфера и максимальное количество байтов для чтения за одну итерацию. См. `HTTPClient.read_chunk_size`.
Установите меньшее значение (например, 4096 для 4 КиБ) при загрузке небольших файлов, чтобы уменьшить использование памяти за счет скорости загрузки.

<a id="entry-ab365f0b8da348"></a>

### `download_file`

Тип `String` · Запись `set_download_file` · Чтение `get_download_file` · По умолчанию `""`

Файл для загрузки. В него будет выведен любой полученный файл.

<a id="entry-e455eef138c3cf"></a>

### `max_redirects`

Тип `int` · Запись `set_max_redirects` · Чтение `get_max_redirects` · По умолчанию `8`

Максимальное количество разрешенных перенаправлений.

<a id="entry-f500c41e9b0663"></a>

### `timeout`

Тип `float` · Запись `set_timeout` · Чтение `get_timeout` · По умолчанию `0.0`

Длительность ожидания до истечения таймаута запроса в секундах (независимо от параметра `Engine.time_scale`). Если `timeout` установлено на `0.0`, запрос никогда не истечет по таймауту.
Для простых запросов, таких как взаимодействие с REST API, рекомендуется установить `timeout` на значение, подходящее для времени ответа сервера (обычно от `1.0` до `10.0`). Это поможет предотвратить нежелательные таймауты, вызванные колебаниями времени ответа, и при этом позволит приложению определять, когда запрос истек по таймауту. Для более крупных запросов, таких как загрузка файлов, рекомендуется установить `timeout` на `0.0`, отключив функцию таймаута. Это поможет предотвратить сбои при больших передачах из-за превышения значения таймаута.

<a id="entry-2460b4e5ab4b5e"></a>

### `use_threads`

Тип `bool` · Запись `set_use_threads` · Чтение `is_using_threads` · По умолчанию `false`

Если `true`, для повышения производительности используется многопоточность.

## Сигналы

<a id="entry-d5317f118b23b0"></a>

### `request_completed(result: int, response_code: int, headers: PackedStringArray, body: PackedByteArray)`

Выдается после завершения запроса.

## Константы и перечисления

<a id="entry-add22bbde6fd5c"></a>

### `RESULT_SUCCESS`

Значение `0` · Перечисление `Result`

Запрос успешен.

<a id="entry-293e70437410dd"></a>

### `RESULT_CHUNKED_BODY_SIZE_MISMATCH`

Значение `1` · Перечисление `Result`

Запрос не выполнен из-за несоответствия между ожидаемым и фактическим размером фрагментированного тела во время передачи. Возможные причины включают сетевые ошибки, неправильную конфигурацию сервера или проблемы с фрагментированным кодированием.

<a id="entry-8f5707d8e85211"></a>

### `RESULT_CANT_CONNECT`

Значение `2` · Перечисление `Result`

Запрос не удался при подключении.

<a id="entry-4cb9496b61aace"></a>

### `RESULT_CANT_RESOLVE`

Значение `3` · Перечисление `Result`

Запрос не удалось разрешить.

<a id="entry-34de8ae706b803"></a>

### `RESULT_CONNECTION_ERROR`

Значение `4` · Перечисление `Result`

Запрос не выполнен из-за ошибки соединения (чтение/запись).

<a id="entry-01e41cc940123d"></a>

### `RESULT_TLS_HANDSHAKE_ERROR`

Значение `5` · Перечисление `Result`

Запрос не выполнен при установлении связи TLS.

<a id="entry-81ce3766c59002"></a>

### `RESULT_NO_RESPONSE`

Значение `6` · Перечисление `Result`

Запрос не получил ответа (пока что).

<a id="entry-ca0c45e8abb082"></a>

### `RESULT_BODY_SIZE_LIMIT_EXCEEDED`

Значение `7` · Перечисление `Result`

Запрос превысил максимальный размер, см. `body_size_limit`.

<a id="entry-9329025c0ad2e4"></a>

### `RESULT_BODY_DECOMPRESS_FAILED`

Значение `8` · Перечисление `Result`

Запрос не выполнен из-за ошибки при распаковке тела ответа. Возможные причины включают неподдерживаемый или неправильный формат сжатия, поврежденные данные или неполную передачу.

<a id="entry-f19145132bfbaa"></a>

### `RESULT_REQUEST_FAILED`

Значение `9` · Перечисление `Result`

Запрос не выполнен (в настоящее время не используется).

<a id="entry-2be0b1fa41ce43"></a>

### `RESULT_DOWNLOAD_FILE_CANT_OPEN`

Значение `10` · Перечисление `Result`

HTTPRequest не смог открыть загружаемый файл.

<a id="entry-f002561dba7146"></a>

### `RESULT_DOWNLOAD_FILE_WRITE_ERROR`

Значение `11` · Перечисление `Result`

HTTPRequest не смог выполнить запись в загружаемый файл.

<a id="entry-ddc4672a739d81"></a>

### `RESULT_REDIRECT_LIMIT_REACHED`

Значение `12` · Перечисление `Result`

Запрос достиг максимального предела перенаправления, см. `max_redirects`.

<a id="entry-70d9ee24745542"></a>

### `RESULT_TIMEOUT`

Значение `13` · Перечисление `Result`

Запрос не выполнен из-за тайм-аута. Если вы ожидаете, что запросы будут выполняться долго, попробуйте увеличить значение `timeout` или установить его на `0.0`, чтобы полностью убрать тайм-аут.

## Дополнительные методы в дампе Windows

<a id="entry-ce9736e5dd264c"></a>

### `set_use_threads(enable: bool) → void`

[http_request.cpp, строка 569](../source/scene/2bb8577b884a08.html#f17)

Записывает значение свойства `use_threads`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83783d66af0ded"></a>

### `is_using_threads() → bool`

[http_request.cpp, строка 576](../source/scene/2bb8577b884a08.html#f18)

Возвращает значение свойства `use_threads`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-42046c8bf7ffc8"></a>

### `set_accept_gzip(enable: bool) → void`

[http_request.cpp, строка 580](../source/scene/2bb8577b884a08.html#f19)

Записывает значение свойства `accept_gzip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-738caa96082a12"></a>

### `is_accepting_gzip() → bool`

[http_request.cpp, строка 584](../source/scene/2bb8577b884a08.html#f20)

Возвращает значение свойства `accept_gzip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2a6389cd2e933b"></a>

### `set_body_size_limit(bytes: int) → void`

[http_request.cpp, строка 588](../source/scene/2bb8577b884a08.html#f21)

Записывает значение свойства `body_size_limit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4f65cbc4d2807d"></a>

### `get_body_size_limit() → int`

[http_request.cpp, строка 594](../source/scene/2bb8577b884a08.html#f22)

Возвращает значение свойства `body_size_limit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-30ebbaf61baad9"></a>

### `set_max_redirects(amount: int) → void`

[http_request.cpp, строка 622](../source/scene/2bb8577b884a08.html#f28)

Записывает значение свойства `max_redirects`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2986197d9dc27"></a>

### `get_max_redirects() → int`

[http_request.cpp, строка 626](../source/scene/2bb8577b884a08.html#f29)

Возвращает значение свойства `max_redirects`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-26bdf817770f2d"></a>

### `set_download_file(path: String) → void`

[http_request.cpp, строка 598](../source/scene/2bb8577b884a08.html#f23)

Записывает значение свойства `download_file`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-53291375e1579f"></a>

### `get_download_file() → String`

[http_request.cpp, строка 604](../source/scene/2bb8577b884a08.html#f24)

Возвращает значение свойства `download_file`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1d215878fb276"></a>

### `set_timeout(timeout: float) → void`

[http_request.cpp, строка 646](../source/scene/2bb8577b884a08.html#f34)

Записывает значение свойства `timeout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2eaa5a3cf73cc4"></a>

### `get_timeout() → float`

[http_request.cpp, строка 651](../source/scene/2bb8577b884a08.html#f35)

Возвращает значение свойства `timeout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-665eb714322cef"></a>

### `set_download_chunk_size(chunk_size: int) → void`

[http_request.cpp, строка 608](../source/scene/2bb8577b884a08.html#f25)

Записывает значение свойства `download_chunk_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3b0f80f67133e"></a>

### `get_download_chunk_size() → int`

[http_request.cpp, строка 614](../source/scene/2bb8577b884a08.html#f26)

Возвращает значение свойства `download_chunk_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/http_request.cpp](../source/scene/2bb8577b884a08.html)
