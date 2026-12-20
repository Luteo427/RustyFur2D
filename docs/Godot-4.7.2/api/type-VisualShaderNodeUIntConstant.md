# VisualShaderNodeUIntConstant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeUIntConstant.xml)

Беззнаковая скалярная целочисленная константа, используемая в графе визуального шейдера.

Переводится на `uint` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `int` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `0`

Беззнаковая целочисленная константа, представляющая состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-71ccb50a74c89a"></a>

### `set_constant(constant: int) → void`

[visual_shader_nodes.cpp, строка 265](../source/modules/da1c5bf4357422.html#f42)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3080d2fd5374f8"></a>

### `get_constant() → int`

[visual_shader_nodes.cpp, строка 273](../source/modules/da1c5bf4357422.html#f43)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
