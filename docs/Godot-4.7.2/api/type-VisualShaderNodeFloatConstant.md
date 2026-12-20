# VisualShaderNodeFloatConstant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeFloatConstant.xml)

Скалярная константа с плавающей точкой, используемая в графе визуального шейдера.

Переводится на язык шейдеров как `float`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `float` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `0.0`

Константа с плавающей точкой, представляющая состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-f745f12880488d"></a>

### `set_constant(constant: float) → void`

[visual_shader_nodes.cpp, строка 141](../source/modules/da1c5bf4357422.html#f16)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3264527103170"></a>

### `get_constant() → float`

[visual_shader_nodes.cpp, строка 149](../source/modules/da1c5bf4357422.html#f17)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
