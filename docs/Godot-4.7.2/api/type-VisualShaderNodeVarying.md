# VisualShaderNodeVarying

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVarying.xml)

Узел визуального шейдера, представляющий «переменное» значение шейдера.

Переменные значения — это переменные шейдера, которые могут передаваться между функциями шейдера, например, из вершинного шейдера во фрагментный шейдер.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-ab1ab999285bd7"></a>

### `varying_name`

Тип `String` · Запись `set_varying_name` · Чтение `get_varying_name` · По умолчанию `"[None]"`

Имя переменной. Должно быть уникальным.

<a id="entry-fa0bf087918a5a"></a>

### `varying_type`

Тип `int` · Запись `set_varying_type` · Чтение `get_varying_type` · Перечисление `VisualShader.VaryingType` · По умолчанию `0`

Тип переменной. Определяет, где можно получить доступ к переменной.

## Дополнительные методы в дампе Windows

<a id="entry-e6ccbb0bbe47ab"></a>

### `set_varying_name(name: String) → void`

[visual_shader.cpp, строка 5521](../source/modules/e5cf25a250a153.html#f298)

Записывает значение свойства `varying_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-495c16e226df6a"></a>

### `get_varying_name() → String`

[visual_shader.cpp, строка 5529](../source/modules/e5cf25a250a153.html#f299)

Возвращает значение свойства `varying_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-351c760dd63c3f"></a>

### `set_varying_type(type: enum::VisualShader.VaryingType) → void`

[visual_shader.cpp, строка 5533](../source/modules/e5cf25a250a153.html#f300)

Записывает значение свойства `varying_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3e4397a93d15c"></a>

### `get_varying_type() → enum::VisualShader.VaryingType`

[visual_shader.cpp, строка 5542](../source/modules/e5cf25a250a153.html#f301)

Возвращает значение свойства `varying_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
