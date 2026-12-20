# VisualShaderNodeTransformConstant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTransformConstant.xml)

Константа [Transform3D](type-Transform3D.md) для использования в графе визуального шейдера.

Константа [Transform3D](type-Transform3D.md), которую можно использовать в качестве входного узла.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `Transform3D` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Константа [Transform3D](type-Transform3D.md), которая представляет состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-c07a072042fccf"></a>

### `set_constant(constant: Transform3D) → void`

[visual_shader_nodes.cpp, строка 657](../source/modules/da1c5bf4357422.html#f122)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b7dccdc5154ee"></a>

### `get_constant() → Transform3D`

[visual_shader_nodes.cpp, строка 665](../source/modules/da1c5bf4357422.html#f123)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
