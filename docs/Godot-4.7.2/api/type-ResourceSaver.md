# ResourceSaver

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceSaver.xml)

Синглтон для сохранения [Resource](type-Resource.md)-ов в файловой системе.

Синглтон для сохранения типов ресурсов в файловой системе.
Он использует множество классов [ResourceFormatSaver](type-ResourceFormatSaver.md), зарегистрированных в движке (встроенных или из плагина), для сохранения данных ресурсов в текстовых (например, `.tres` или `.tscn`) или двоичных файлах (например, `.res` или `.scn`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-5fbf3b7ca51772"></a>

### `add_resource_format_saver(format_saver: ResourceFormatSaver, at_front: bool = false) → void`

[core_bind.cpp, строка 195](../source/core/4d5744a7510ae3.html#f18) · [resource_saver.cpp, строка 185](../source/core/d2b1dac704449d.html#f10)

Регистрирует новый [ResourceFormatSaver](type-ResourceFormatSaver.md). ResourceSaver будет использовать ResourceFormatSaver, как описано в `save`. 
Этот метод выполняется неявно для ResourceFormatSavers, написанных на GDScript (см. [ResourceFormatSaver](type-ResourceFormatSaver.md) для получения дополнительной информации).

<a id="entry-470bfa63a5bc73"></a>

### `get_recognized_extensions(type: Resource) → PackedStringArray`

[core_bind.cpp, строка 184](../source/core/4d5744a7510ae3.html#f17) · [resource_saver.cpp, строка 178](../source/core/d2b1dac704449d.html#f9)

Возвращает список расширений, доступных для сохранения ресурса заданного типа.

<a id="entry-ac71aae3762f96"></a>

### `get_resource_id_for_path(path: String, generate: bool = false) → int`

[core_bind.cpp, строка 205](../source/core/4d5744a7510ae3.html#f20) · [resource_saver.cpp, строка 285](../source/core/d2b1dac704449d.html#f16)

Возвращает идентификатор ресурса для указанного пути. Если `generate` равен `true`, будет сгенерирован новый идентификатор ресурса, если он для пути не найден. Если `generate` равен `false` и путь не найден, возвращается `ResourceUID.INVALID_ID`.

<a id="entry-9718d3ea90b101"></a>

### `remove_resource_format_saver(format_saver: ResourceFormatSaver) → void`

[core_bind.cpp, строка 200](../source/core/4d5744a7510ae3.html#f19) · [resource_saver.cpp, строка 200](../source/core/d2b1dac704449d.html#f11)

Отменяет регистрацию указанного [ResourceFormatSaver](type-ResourceFormatSaver.md).

<a id="entry-2d0e1d9987af04"></a>

### `save(resource: Resource, path: String = "", flags: int = 0) → int`

[core_bind.cpp, строка 176](../source/core/4d5744a7510ae3.html#f15) · [resource_saver.cpp, строка 102](../source/core/d2b1dac704449d.html#f6)

Перечисление результата `Error`

Аргумент `flags` · Перечисление `ResourceSaver.SaverFlags` · Битовая маска `true`

Сохраняет ресурс на диске по указанному пути, используя [ResourceFormatSaver](type-ResourceFormatSaver.md), который распознает объект ресурса. Если `path` пуст, [ResourceSaver](type-ResourceSaver.md) попытается использовать `Resource.resource_path`.
Можно указать битовую маску `flags` для настройки поведения сохранения.
Возвращает `OK` при успешном выполнении.
**Примечание:** Когда проект запущен, любой сгенерированный UID, связанный с ресурсом, не будет сохранен, поскольку требуемый код выполняется только в режиме редактора.

<a id="entry-a3735e5fdc0f69"></a>

### `set_uid(resource: String, uid: int) → int`

[core_bind.cpp, строка 180](../source/core/4d5744a7510ae3.html#f16) · [resource_saver.cpp, строка 157](../source/core/d2b1dac704449d.html#f7)

Перечисление результата `Error`

Устанавливает UID указанного пути `resource` на `uid`. Вы можете сгенерировать новый UID с помощью `ResourceUID.create_id`.
Поскольку ресурсы обычно получают UID автоматически, этот метод полезен только в очень особых случаях.

## Константы и перечисления

<a id="entry-7de455b13a76fe"></a>

### `FLAG_NONE`

Значение `0` · Перечисление `SaverFlags` · Битовая маска `true`

Нет возможности экономии ресурсов.

<a id="entry-36e87311c96798"></a>

### `FLAG_RELATIVE_PATHS`

Значение `1` · Перечисление `SaverFlags` · Битовая маска `true`

Сохраните ресурс с путем относительно сцены, которая его использует.

<a id="entry-1155998ee47811"></a>

### `FLAG_BUNDLE_RESOURCES`

Значение `2` · Перечисление `SaverFlags` · Битовая маска `true`

Пакеты внешних ресурсов.

<a id="entry-23f124ec3df1a9"></a>

### `FLAG_CHANGE_PATH`

Значение `4` · Перечисление `SaverFlags` · Битовая маска `true`

Изменяет `Resource.resource_path` сохраненного ресурса в соответствии с его новым местоположением.

<a id="entry-d618a2510d644d"></a>

### `FLAG_OMIT_EDITOR_PROPERTIES`

Значение `8` · Перечисление `SaverFlags` · Битовая маска `true`

Не сохраняйте метаданные, специфичные для редактора (идентифицируемые префиксом `__editor`).

<a id="entry-ed4a9b91ae52e5"></a>

### `FLAG_SAVE_BIG_ENDIAN`

Значение `16` · Перечисление `SaverFlags` · Битовая маска `true`

Сохранить как big endian (см. `FileAccess.big_endian`).

<a id="entry-b27dd2c782414f"></a>

### `FLAG_COMPRESS`

Значение `32` · Перечисление `SaverFlags` · Битовая маска `true`

Сжимать ресурс при сохранении с помощью `FileAccess.COMPRESSION_ZSTD`. Доступно только для двоичных типов ресурсов.

<a id="entry-947b415df79344"></a>

### `FLAG_REPLACE_SUBRESOURCE_PATHS`

Значение `64` · Перечисление `SaverFlags` · Битовая маска `true`

Перенять пути сохраненных подресурсов (см. `Resource.take_over_path`).

## Реализация в исходниках

- [core/io/resource_saver.cpp](../source/core/d2b1dac704449d.html)
- [core/io/resource_saver.h](../source/core/e52699d9fce34a.html)
