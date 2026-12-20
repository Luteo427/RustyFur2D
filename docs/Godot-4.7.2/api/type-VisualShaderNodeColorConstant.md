# VisualShaderNodeColorConstant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeColorConstant.xml)

Константа [Color](type-Color.md), используемая в графе визуального шейдера.

Имеет два выходных порта, представляющих каналы RGB и альфа [Color](type-Color.md).
Переведено в `vec3 rgb` и `float alpha` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `Color` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `Color(1, 1, 1, 1)`

Константа [Color](type-Color.md), которая представляет состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-3c0c31b511dd4a"></a>

### `set_constant(constant: Color) → void`

[visual_shader_nodes.cpp, строка 389](../source/modules/da1c5bf4357422.html#f68)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-19a26cef932c3d"></a>

### `get_constant() → Color`

[visual_shader_nodes.cpp, строка 397](../source/modules/da1c5bf4357422.html#f69)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
