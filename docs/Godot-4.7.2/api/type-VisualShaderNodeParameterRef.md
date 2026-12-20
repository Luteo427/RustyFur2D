# VisualShaderNodeParameterRef

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParameterRef.xml)

Ссылка на существующий [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md).

Создание ссылки на [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) позволяет легко повторно использовать этот параметр в разных шейдерах или на разных этапах шейдера.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-2d87693710d98f"></a>

### `parameter_name`

Тип `String` · Запись `set_parameter_name` · Чтение `get_parameter_name` · По умолчанию `"[None]"`

Имя параметра, на который указывает эта ссылка.

## Дополнительные методы в дампе Windows

<a id="entry-29888c91d45f17"></a>

### `set_parameter_name(name: String) → void`

[visual_shader.cpp, строка 4055](../source/modules/e5cf25a250a153.html#f169)

Записывает значение свойства `parameter_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40161dc4e42607"></a>

### `get_parameter_name() → String`

[visual_shader.cpp, строка 4071](../source/modules/e5cf25a250a153.html#f171)

Возвращает значение свойства `parameter_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
