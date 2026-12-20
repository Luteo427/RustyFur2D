# VisualShaderNodeVec2Constant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVec2Constant.xml)

Константа [Vector2](type-Vector2.md), которая будет использоваться в графе визуального шейдера.

Константа [Vector2](type-Vector2.md), которую можно использовать в качестве входного узла.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `Vector2` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `Vector2(0, 0)`

Константа [Vector2](type-Vector2.md), которая представляет состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-3760441ec0a6d4"></a>

### `set_constant(constant: Vector2) → void`

[visual_shader_nodes.cpp, строка 451](../source/modules/da1c5bf4357422.html#f81)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a05558600ff2eb"></a>

### `get_constant() → Vector2`

[visual_shader_nodes.cpp, строка 459](../source/modules/da1c5bf4357422.html#f82)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
