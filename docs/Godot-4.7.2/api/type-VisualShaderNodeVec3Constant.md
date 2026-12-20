# VisualShaderNodeVec3Constant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVec3Constant.xml)

Константа [Vector3](type-Vector3.md), которая будет использоваться в графе визуального шейдера.

Константа [Vector3](type-Vector3.md), которую можно использовать в качестве входного узла.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `Vector3` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `Vector3(0, 0, 0)`

Константа [Vector3](type-Vector3.md), которая представляет состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-936bf581e026af"></a>

### `set_constant(constant: Vector3) → void`

[visual_shader_nodes.cpp, строка 513](../source/modules/da1c5bf4357422.html#f94)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-45894fee37646b"></a>

### `get_constant() → Vector3`

[visual_shader_nodes.cpp, строка 521](../source/modules/da1c5bf4357422.html#f95)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
