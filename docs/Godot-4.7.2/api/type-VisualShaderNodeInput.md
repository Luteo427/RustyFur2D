# VisualShaderNodeInput

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeInput.xml)

Представляет входной параметр шейдера в графе визуального шейдера.

Предоставляет доступ к входным переменным (встроенным), доступным для шейдера. См. справочник по шейдингу для списка доступных встроенных функций для каждого типа шейдера (проверьте раздел `Учебники` для ссылки).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Shading reference index](../manual/tutorials/shaders/shader_reference/index.html)

## Методы

<a id="entry-87040091b32b74"></a>

### `get_input_real_name() → String`

[visual_shader.cpp, строка 3789](../source/modules/e5cf25a250a153.html#f146)

Модификаторы `const`

Возвращает переведенное имя текущей константы в Godot Shader Language. Например, `"ALBEDO"`, если `input_name` равен `"albedo"`.

## Свойства

<a id="entry-7b73a34ac6d667"></a>

### `input_name`

Тип `String` · Запись `set_input_name` · Чтение `get_input_name` · По умолчанию `"[None]"`

Одна из нескольких входных констант в нижнем регистре, например: «vertex» (`VERTEX`) или «point_size» (`POINT_SIZE`).

## Сигналы

<a id="entry-9373d9593c4cb4"></a>

### `input_type_changed()`

Вызывается при изменении ввода через `input_name`.

## Дополнительные методы в дампе Windows

<a id="entry-4589f978d1dc1e"></a>

### `set_input_name(name: String) → void`

[visual_shader.cpp, строка 3776](../source/modules/e5cf25a250a153.html#f144)

Записывает значение свойства `input_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a16832a04ad56f"></a>

### `get_input_name() → String`

[visual_shader.cpp, строка 3785](../source/modules/e5cf25a250a153.html#f145)

Возвращает значение свойства `input_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
