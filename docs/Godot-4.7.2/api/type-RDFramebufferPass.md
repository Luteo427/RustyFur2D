# RDFramebufferPass

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDFramebufferPass.xml)

Описание прикрепления прохода кадрового буфера (используется [RenderingDevice](type-RenderingDevice.md)).

Этот класс содержит список описаний прикреплений для прохода буфера кадра. Каждый указывает с индексом на ранее предоставленный список прикреплений текстур.
Многопроходные буферы кадра могут оптимизировать некоторые конфигурации на мобильных устройствах. На настольных компьютерах они дают мало преимуществ или вообще не дают их.
Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-e26d7052f8f95a"></a>

### `color_attachments`

Тип `PackedInt32Array` · Запись `set_color_attachments` · Чтение `get_color_attachments` · По умолчанию `PackedInt32Array()`

Цветовые вложения в порядке, начиная с 0. Если это вложение не используется шейдером, передайте ATTACHMENT_UNUSED для пропуска.

<a id="entry-1f080abb61ee64"></a>

### `depth_attachment`

Тип `int` · Запись `set_depth_attachment` · Чтение `get_depth_attachment` · По умолчанию `-1`

Прикрепление глубины. ATTACHMENT_UNUSED следует использовать, если для этого прохода не требуется буфер глубины.

<a id="entry-788a24f7bb7704"></a>

### `input_attachments`

Тип `PackedInt32Array` · Запись `set_input_attachments` · Чтение `get_input_attachments` · По умолчанию `PackedInt32Array()`

Используется для многопроходных кадровых буферов (более одного прохода рендеринга). Преобразует вложение во входные данные. Убедитесь, что вы также правильно указали его в [RDUniform](type-RDUniform.md) для набора uniform.

<a id="entry-5ad98960a7e234"></a>

### `preserve_attachments`

Тип `PackedInt32Array` · Запись `set_preserve_attachments` · Чтение `get_preserve_attachments` · По умолчанию `PackedInt32Array()`

Вложения, которые необходимо сохранить в этом проходе (в противном случае они будут стерты).

<a id="entry-45e0fd9769d14a"></a>

### `resolve_attachments`

Тип `PackedInt32Array` · Запись `set_resolve_attachments` · Чтение `get_resolve_attachments` · По умолчанию `PackedInt32Array()`

Если цветовые вложения являются мультисэмплированными, могут быть предоставлены немультисэмплированные разрешающие вложения.

## Константы и перечисления

<a id="entry-3e6d9731d28016"></a>

### `ATTACHMENT_UNUSED`

Значение `-1`

Вложение не используется.

## Дополнительные методы в дампе Windows

<a id="entry-48ef49170bfcca"></a>

### `set_color_attachments(p_member: PackedInt32Array) → void`

Записывает значение свойства `color_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e00613ee7fde5"></a>

### `get_color_attachments() → PackedInt32Array`

Возвращает значение свойства `color_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2cc08b5bb65d40"></a>

### `set_input_attachments(p_member: PackedInt32Array) → void`

Записывает значение свойства `input_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78fc4bf68c254e"></a>

### `get_input_attachments() → PackedInt32Array`

Возвращает значение свойства `input_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe4bcaa0c99870"></a>

### `set_resolve_attachments(p_member: PackedInt32Array) → void`

Записывает значение свойства `resolve_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7231eae4dce149"></a>

### `get_resolve_attachments() → PackedInt32Array`

Возвращает значение свойства `resolve_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11bd881348c727"></a>

### `set_preserve_attachments(p_member: PackedInt32Array) → void`

Записывает значение свойства `preserve_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e28f52ca946df"></a>

### `get_preserve_attachments() → PackedInt32Array`

Возвращает значение свойства `preserve_attachments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da2a07694c0d05"></a>

### `set_depth_attachment(p_member: int) → void`

Записывает значение свойства `depth_attachment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-104d04d9beab41"></a>

### `get_depth_attachment() → int`

Возвращает значение свойства `depth_attachment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
