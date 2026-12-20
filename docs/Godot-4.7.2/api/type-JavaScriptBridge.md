# JavaScriptBridge

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JavaScriptBridge.xml)

Синглтон, который связывает движок с контекстом JavaScript браузера при веб-экспорте.

Синглтон JavaScriptBridge реализован только в экспорте Web. Он используется для доступа к контексту JavaScript браузера. Это позволяет взаимодействовать со встроенными страницами или вызывать сторонние JavaScript API.
**Примечание:** Этот синглтон можно отключить во время сборки для повышения безопасности. По умолчанию синглтон JavaScriptBridge включён. В официальных шаблонах экспорта синглтон JavaScriptBridge также включён. Подробнее см. в разделе [Компиляция для Web](../manual/engine_details/development/compiling/compiling_for_web.html) в документации.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [The JavaScriptBridge singleton](../manual/tutorials/platform/web/javascript_bridge.html)

## Методы

<a id="entry-1aa4e5ba1d086f"></a>

### `create_callback(callable: Callable) → JavaScriptObject`

[javascript_bridge_singleton.cpp, строка 296](../source/platform/c03020e7a37d62.html#f14) · [api.cpp, строка 93](../source/platform/c175417b1e75f7.html#f8)

Создает ссылку на [Callable](type-Callable.md), которую можно использовать в качестве обратного вызова JavaScript. Ссылка должна сохраняться до тех пор, пока не произойдет обратный вызов, иначе она не будет вызвана вообще. См. [JavaScriptObject](type-JavaScriptObject.md) для использования.
**Примечание:** Функция обратного вызова должна принимать ровно один аргумент [Array](type-Array.md), который будет объектом JavaScript [arguments](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/arguments), преобразованным в массив.

<a id="entry-56eb6d82826bbc"></a>

### `create_object(object: String) → Variant`

Модификаторы `vararg`

Создает новый объект JavaScript с помощью конструктора `new`. `object` должен быть допустимым свойством JavaScript `window`. См. [JavaScriptObject](type-JavaScriptObject.md) для использования.

<a id="entry-4aad3d512761d8"></a>

### `download_buffer(buffer: PackedByteArray, name: String, mime: String = "application/octet-stream") → void`

[javascript_bridge_singleton.cpp, строка 400](../source/platform/c03020e7a37d62.html#f21) · [api.cpp, строка 135](../source/platform/c175417b1e75f7.html#f15)

Предлагает пользователю загрузить файл, содержащий указанный `buffer`. Файл будет иметь заданные `name` и `mime` тип.
**Примечание:** Браузер может переопределить [MIME-тип](https://en.wikipedia.org/wiki/Media_type), предоставленный на основе расширения файла `name`.
**Примечание:** Браузеры могут блокировать загрузку, если `download_buffer` не вызывается из взаимодействия с пользователем (например, нажатием кнопки).
**Примечание:** Браузеры могут запрашивать у пользователя разрешение или блокировать загрузку, если несколько запросов на загрузку выполняются в быстрой последовательности.

<a id="entry-87a03b90fda3c7"></a>

### `eval(code: String, use_global_execution_context: bool = false) → Variant`

[javascript_bridge_singleton.cpp, строка 352](../source/platform/c03020e7a37d62.html#f18) · [api.cpp, строка 85](../source/platform/c175417b1e75f7.html#f6)

Выполнить строку `code` как код JavaScript в окне браузера. Это вызов фактической глобальной функции JavaScript `eval()`.
Если `use_global_execution_context` равен `true`, код будет оценен в глобальном контексте выполнения. В противном случае он оценен в контексте выполнения функции в среде выполнения движка.

<a id="entry-71d7264e041c4e"></a>

### `force_fs_sync() → void`

[javascript_bridge_singleton.cpp, строка 412](../source/platform/c03020e7a37d62.html#f24) · [api.cpp, строка 132](../source/platform/c175417b1e75f7.html#f14)

Принудительная синхронизация постоянной файловой системы (если включено).
**Примечание:** Это полезно только для модулей или расширений, которые не могут использовать [FileAccess](type-FileAccess.md) для записи файлов.

<a id="entry-f20761a2a17f7c"></a>

### `get_interface(interface: String) → JavaScriptObject`

[javascript_bridge_singleton.cpp, строка 303](../source/platform/c03020e7a37d62.html#f15) · [api.cpp, строка 89](../source/platform/c175417b1e75f7.html#f7)

Возвращает интерфейс к объекту JavaScript, который может использоваться скриптами. `interface` должен быть допустимым свойством ` window` JavaScript. Обратный вызов должен принимать один аргумент [Array](type-Array.md), который будет содержать аргументы `arguments`. См. [JavaScriptObject](type-JavaScriptObject.md) для использования.

<a id="entry-3919893c19f032"></a>

### `is_js_buffer(javascript_object: JavaScriptObject) → bool`

[javascript_bridge_singleton.cpp, строка 377](../source/platform/c03020e7a37d62.html#f19) · [api.cpp, строка 97](../source/platform/c175417b1e75f7.html#f9)

Возвращает `true`, если заданный `javascript_object` имеет тип [ArrayBuffer](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/ArrayBuffer), [DataView](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/DataView) или один из множества типов [объектов массива](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray).

<a id="entry-799f20007b9e79"></a>

### `js_buffer_to_packed_byte_array(javascript_buffer: JavaScriptObject) → PackedByteArray`

[javascript_bridge_singleton.cpp, строка 385](../source/platform/c03020e7a37d62.html#f20) · [api.cpp, строка 101](../source/platform/c175417b1e75f7.html#f10)

Возвращает копию содержимого `javascript_buffer` в виде [PackedByteArray](type-PackedByteArray.md). См. также `is_js_buffer`.

<a id="entry-635df436e7ca04"></a>

### `pwa_needs_update() → bool`

[javascript_bridge_singleton.cpp, строка 404](../source/platform/c03020e7a37d62.html#f22) · [api.cpp, строка 124](../source/platform/c175417b1e75f7.html#f12)

Модификаторы `const`

Возвращает `true`, если новая версия прогрессивного веб-приложения ожидает активации.
**Примечание:** Актуально только при экспорте в качестве прогрессивного веб-приложения.

<a id="entry-aa94405c44e9c5"></a>

### `pwa_update() → int`

[javascript_bridge_singleton.cpp, строка 408](../source/platform/c03020e7a37d62.html#f23) · [api.cpp, строка 128](../source/platform/c175417b1e75f7.html#f13)

Перечисление результата `Error`

Выполняет обновление прогрессивного веб-приложения в реальном времени. Принудительно устанавливает новую версию и перезагружает страницу.
**Примечание:** Ваше приложение будет **перезагружено во всех вкладках браузера**.
**Примечание:** Актуально только при экспорте в качестве прогрессивного веб-приложения и `pwa_needs_update` возвращает `true`.

## Сигналы

<a id="entry-6035274cee2cb0"></a>

### `pwa_update_available()`

Выдается, когда обнаружено обновление для этого прогрессивного веб-приложения, но оно ожидает активации, поскольку активна предыдущая версия. См. `pwa_update`, чтобы принудительно выполнить обновление немедленно.

## Реализация в исходниках

- [platform/web/api/api.cpp](../source/platform/c175417b1e75f7.html)
- [platform/web/javascript_bridge_singleton.cpp](../source/platform/c03020e7a37d62.html)
