# ResourceLoader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceLoader.xml)

Синглтон для загрузки файлов ресурсов.

Одиночный объект, используемый для загрузки файлов ресурсов из файловой системы.
Он использует множество классов [ResourceFormatLoader](type-ResourceFormatLoader.md), зарегистрированных в движке (встроенных или из плагина), для загрузки файлов в память и преобразования их в формат, который может использоваться движком.
**Примечание:** Сначала необходимо импортировать файлы в движок, чтобы загрузить их с помощью `load`. Если вы хотите загрузить [Image](type-Image.md) во время выполнения, вы можете использовать `Image.load`. Если вы хотите импортировать аудиофайлы, вы можете использовать фрагмент, описанный в `AudioStreamMP3.data`.
**Примечание:** Нересурсные файлы, такие как текстовые файлы, нельзя прочитать с помощью [ResourceLoader](type-ResourceLoader.md). Вместо этого используйте [FileAccess](type-FileAccess.md) для этих файлов и имейте в виду, что нересурсные файлы по умолчанию не экспортируются (см. примечания в описании класса [FileAccess](type-FileAccess.md) для получения инструкций по их экспорту).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Threaded Loading Demo](https://godotengine.org/asset-library/asset/2778)
- [Operating System Testing Demo](https://godotengine.org/asset-library/asset/2789)

## Методы

<a id="entry-8a68be690f85d8"></a>

### `add_resource_format_loader(format_loader: ResourceFormatLoader, at_front: bool = false) → void`

[core_bind.cpp, строка 97](../source/core/4d5744a7510ae3.html#f5) · [resource_loader.cpp, строка 1270](../source/core/b7b3942bb4b4be.html#f42)

Регистрирует новый [ResourceFormatLoader](type-ResourceFormatLoader.md). ResourceLoader будет использовать ResourceFormatLoader, как описано в `load`. 
Этот метод выполняется неявно для ResourceFormatLoaders, написанных на GDScript (см. [ResourceFormatLoader](type-ResourceFormatLoader.md) для получения дополнительной информации).

<a id="entry-86750c22662d7b"></a>

### `exists(path: String, type_hint: String = "") → bool`

[core_bind.cpp, строка 133](../source/core/4d5744a7510ae3.html#f11) · [resource_loader.cpp, строка 1247](../source/core/b7b3942bb4b4be.html#f41)

Возвращает, существует ли распознанный ресурс для указанного `path`.
Необязательный `type_hint` может использоваться для дальнейшего указания типа [Resource](type-Resource.md), который должен обрабатываться [ResourceFormatLoader](type-ResourceFormatLoader.md). Все, что наследуется от [Resource](type-Resource.md), может использоваться как подсказка типа, например [Image](type-Image.md).
**Примечание:** Если вы используете `Resource.take_over_path`, этот метод вернет `true` для принятого пути, даже если ресурс не был сохранен (т. е. существует только в кэше ресурсов).

<a id="entry-567e1f2561ac34"></a>

### `get_cached_ref(path: String) → Resource`

[core_bind.cpp, строка 128](../source/core/4d5744a7510ae3.html#f10)

Возвращает ссылку на кэшированный ресурс для указанного `path`.
**Примечание:** Если ресурс не кэширован, возвращаемый [Resource](type-Resource.md) будет недействительным.

<a id="entry-294fc8ed6c3de7"></a>

### `get_dependencies(path: String) → PackedStringArray`

[core_bind.cpp, строка 111](../source/core/4d5744a7510ae3.html#f8) · [resource_loader.cpp, строка 1348](../source/core/b7b3942bb4b4be.html#f47)

Возвращает зависимости для ресурса по указанному `path`.
Каждая зависимость — это строка, которую можно разделить на секции с помощью `::`. Секция может быть одна или три, при этом вторая секция всегда пуста. Если секция одна, она содержит путь к файлу. Если секции три, первая секция содержит UID, а третья — резервный путь.


```
for dependency in ResourceLoader.get_dependencies(path):
	if dependency.contains("::"):
		print(dependency.get_slice("::", 0)) # Печатает UID.
		print(dependency.get_slice("::", 2)) # Печатает резервный путь.
	else:
		print(dependency) # Печатает путь.
```

<a id="entry-d09ce6eefe991d"></a>

### `get_recognized_extensions_for_type(type: String) → PackedStringArray`

[core_bind.cpp, строка 86](../source/core/4d5744a7510ae3.html#f4) · [resource_loader.cpp, строка 141](../source/core/b7b3942bb4b4be.html#f10)

Возвращает список распознанных расширений для типа ресурса.

<a id="entry-63d88f595c8679"></a>

### `get_resource_uid(path: String) → int`

[core_bind.cpp, строка 137](../source/core/4d5744a7510ae3.html#f12) · [resource_loader.cpp, строка 1412](../source/core/b7b3942bb4b4be.html#f52)

Возвращает идентификатор, связанный с указанным путем к ресурсу, или `-1`, если такой идентификатор не существует.

<a id="entry-a1251f18cd2017"></a>

### `has_cached(path: String) → bool`

[core_bind.cpp, строка 123](../source/core/4d5744a7510ae3.html#f9)

Возвращает, доступен ли кэшированный ресурс для указанного `path`.
После загрузки ресурса движком он кэшируется в памяти для более быстрого доступа, и будущие вызовы метода `load` будут использовать кэшированную версию. Кэшированный ресурс можно переопределить, используя `Resource.take_over_path` для нового ресурса для того же пути.

<a id="entry-5693bd7382a8b8"></a>

### `list_directory(directory_path: String) → PackedStringArray`

[core_bind.cpp, строка 141](../source/core/4d5744a7510ae3.html#f13) · [resource_loader.cpp, строка 1720](../source/core/b7b3942bb4b4be.html#f68)

Перечисляет каталог, возвращая все ресурсы и подкаталоги, содержащиеся в нем. Файлы ресурсов имеют исходные имена файлов, которые видны в редакторе перед экспортом. К каталогам добавлены `"/"`.


```
# Выводит ["extra_data/", "model.gltf", "model.tscn", "model_slime.png"]
print(ResourceLoader.list_directory("res://assets/enemies/slime"))
```


**Примечание:** Порядок файлов и каталогов, возвращаемых этим методом, не является детерминированным и может различаться в зависимости от операционной системы.
**Примечание:** Чтобы нормально пройти по файловой системе, см. [DirAccess](type-DirAccess.md).

<a id="entry-6828b32964a0aa"></a>

### `load(path: String, type_hint: String = "", cache_mode: int = 1) → Resource`

[core_bind.cpp, строка 78](../source/core/4d5744a7510ae3.html#f3) · [resource_loader.cpp, строка 725](../source/core/b7b3942bb4b4be.html#f25)

Аргумент `cache_mode` · Перечисление `ResourceLoader.CacheMode`

Загружает ресурс по указанному `path`, кэшируя результат для дальнейшего доступа.
Зарегистрированные [ResourceFormatLoader](type-ResourceFormatLoader.md) запрашиваются последовательно, чтобы найти первый, который может обработать расширение файла, а затем пытаются загрузить. Если загрузка не удалась, также пытаются загрузить оставшиеся ResourceFormatLoader.
Необязательный `type_hint` может использоваться для дальнейшего указания типа [Resource](type-Resource.md), который должен обрабатываться [ResourceFormatLoader](type-ResourceFormatLoader.md). Все, что наследуется от [Resource](type-Resource.md), может использоваться в качестве подсказки типа, например [Image](type-Image.md).
Свойство `cache_mode` определяет, следует ли и как использовать или обновлять кэш при загрузке ресурса.
Возвращает пустой ресурс, если ни один [ResourceFormatLoader](type-ResourceFormatLoader.md) не может обработать файл, и выводит ошибку, если файл не найден по указанному пути.
GDScript имеет упрощенный встроенный метод `@GDScript.load`, который можно использовать в большинстве ситуаций, оставляя использование [ResourceLoader](type-ResourceLoader.md) для более сложных сценариев.
**Примечание:** Если `ProjectSettings.editor/export/convert_text_resources_to_binary` имеет значение `true`, `@GDScript.load` не сможет прочитать преобразованные файлы в экспортированном проекте. Если вы полагаетесь на загрузку файлов, присутствующих в PCK, во время выполнения, установите `ProjectSettings.editor/export/convert_text_resources_to_binary` на `false`.
**Примечание:** Относительные пути будут иметь префикс `"res://"` перед загрузкой, чтобы избежать непредвиденных результатов, убедитесь, что ваши пути абсолютные.

<a id="entry-21748a5f825b28"></a>

### `load_threaded_get(path: String) → Resource`

[core_bind.cpp, строка 72](../source/core/4d5744a7510ae3.html#f2) · [resource_loader.cpp, строка 932](../source/core/b7b3942bb4b4be.html#f29)

Возвращает ресурс, загруженный `load_threaded_request`.
Если это вызывается до завершения потока загрузки (т. е. `load_threaded_get_status` не является `THREAD_LOAD_LOADED`), вызывающий поток будет заблокирован до тех пор, пока ресурс не завершит загрузку. Однако рекомендуется использовать `load_threaded_get_status`, чтобы узнать, когда загрузка фактически завершена.

<a id="entry-d3e7b1dd600aa6"></a>

### `load_threaded_get_status(path: String, progress: Array = []) → int`

[core_bind.cpp, строка 59](../source/core/4d5744a7510ae3.html#f1) · [resource_loader.cpp, строка 887](../source/core/b7b3942bb4b4be.html#f28)

Перечисление результата `ResourceLoader.ThreadLoadStatus`

Возвращает статус операции потоковой загрузки, запущенной с помощью `load_threaded_request` для ресурса в `path`.
Переменная массива может быть дополнительно передана через `progress` и вернет одноэлементный массив, содержащий отношение завершения потоковой загрузки (между `0.0` и `1.0`).
**Примечание:** Рекомендуемый способ использования этого метода — вызывать его во время разных кадров (например, в `Node._process`, а не в цикле).

<a id="entry-22439b066c733d"></a>

### `load_threaded_request(path: String, type_hint: String = "", use_sub_threads: bool = false, cache_mode: int = 1) → int`

[core_bind.cpp, строка 55](../source/core/4d5744a7510ae3.html#f0) · [resource_loader.cpp, строка 700](../source/core/b7b3942bb4b4be.html#f22)

Перечисление результата `Error`

Аргумент `cache_mode` · Перечисление `ResourceLoader.CacheMode`

Загружает ресурс с помощью потоков. Если `use_sub_threads` равен `true`, для загрузки ресурса будет использоваться несколько потоков, что ускоряет загрузку, но может повлиять на основной поток (и, таким образом, вызвать замедление игры).
Параметр `cache_mode` определяет, следует ли и как использовать или обновлять кэш при загрузке ресурса.

<a id="entry-15f44c019d204f"></a>

### `remove_resource_format_loader(format_loader: ResourceFormatLoader) → void`

[core_bind.cpp, строка 102](../source/core/4d5744a7510ae3.html#f6) · [resource_loader.cpp, строка 1285](../source/core/b7b3942bb4b4be.html#f43)

Отменяет регистрацию указанного [ResourceFormatLoader](type-ResourceFormatLoader.md).

<a id="entry-106bb82726a649"></a>

### `set_abort_on_missing_resources(abort: bool) → void`

[core_bind.cpp, строка 107](../source/core/4d5744a7510ae3.html#f7) · [resource_loader.h, строка 295](../source/core/8830a2df86f8e3.html#f11)

Изменяет поведение при отсутствии подресурсов. Поведение по умолчанию — прерывание загрузки.

## Константы и перечисления

<a id="entry-06cc5472d4fbd5"></a>

### `THREAD_LOAD_INVALID_RESOURCE`

Значение `0` · Перечисление `ThreadLoadStatus`

Ресурс недействителен или не был загружен с помощью `load_threaded_request`.

<a id="entry-923ecfcbdf3be7"></a>

### `THREAD_LOAD_IN_PROGRESS`

Значение `1` · Перечисление `ThreadLoadStatus`

Ресурс все еще загружается.

<a id="entry-3b0ad6f9385619"></a>

### `THREAD_LOAD_FAILED`

Значение `2` · Перечисление `ThreadLoadStatus`

Вас постигла неудача, во время загрузки произошла ошибка.

<a id="entry-c27078beb72b1f"></a>

### `THREAD_LOAD_LOADED`

Значение `3` · Перечисление `ThreadLoadStatus`

Ресурс успешно загружен и к нему можно получить доступ через `load_threaded_get`.

<a id="entry-d430de31ed40d9"></a>

### `CACHE_MODE_IGNORE`

Значение `0` · Перечисление `CacheMode`

Ни основной ресурс (тот, который был запрошен для загрузки), ни какой-либо из его подресурсов не извлекается из кэша и не сохраняется в нем. Зависимости (внешние ресурсы) загружаются с `CACHE_MODE_REUSE`.

<a id="entry-bd4da8a32f7f08"></a>

### `CACHE_MODE_REUSE`

Значение `1` · Перечисление `CacheMode`

Основной ресурс (тот, который был запрошен для загрузки), его подресурсы и его зависимости (внешние ресурсы) извлекаются из кэша, если они присутствуют, а не загружаются. Те, которые не кэшируются, загружаются и затем сохраняются в кэше. Те же правила рекурсивно распространяются вниз по дереву зависимостей (внешние ресурсы).

<a id="entry-1ba077b2918641"></a>

### `CACHE_MODE_REPLACE`

Значение `2` · Перечисление `CacheMode`

Как `CACHE_MODE_REUSE`, но кэш проверяется для основного ресурса (того, который запрашивается для загрузки), а также для каждого из его подресурсов. Те, которые уже находятся в кэше, пока загруженные и кэшированные типы совпадают, обновляют свои данные из хранилища в уже существующие экземпляры. В противном случае они воссоздаются как совершенно новые объекты.

<a id="entry-12b65169bb819d"></a>

### `CACHE_MODE_IGNORE_DEEP`

Значение `3` · Перечисление `CacheMode`

Подобно `CACHE_MODE_IGNORE`, но распространяется рекурсивно вниз по дереву зависимостей (внешние ресурсы).

<a id="entry-b00689250555e3"></a>

### `CACHE_MODE_REPLACE_DEEP`

Значение `4` · Перечисление `CacheMode`

Подобно `CACHE_MODE_REPLACE`, но распространяется рекурсивно вниз по дереву зависимостей (внешние ресурсы).

## Реализация в исходниках

- [core/io/resource_loader.cpp](../source/core/b7b3942bb4b4be.html)
- [core/io/resource_loader.h](../source/core/8830a2df86f8e3.html)
