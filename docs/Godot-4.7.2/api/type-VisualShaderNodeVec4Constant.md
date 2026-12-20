# VisualShaderNodeVec4Constant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVec4Constant.xml)

Константа 4D-вектора, используемая в графе визуального шейдера.

Постоянный 4D-вектор, который можно использовать в качестве входного узла.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `Quaternion` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `Quaternion(0, 0, 0, 1)`

Константа 4D-вектора (представленная в виде [Quaternion](type-Quaternion.md)), которая представляет состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-2751e900d1c47d"></a>

### `set_constant(constant: Quaternion) → void`

[visual_shader_nodes.cpp, строка 575](../source/modules/da1c5bf4357422.html#f107)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5f5260de921e1"></a>

### `get_constant() → Quaternion`

[visual_shader_nodes.cpp, строка 583](../source/modules/da1c5bf4357422.html#f108)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
