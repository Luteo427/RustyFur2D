# VisualShaderNodeBooleanConstant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeConstant](type-VisualShaderNodeConstant.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeBooleanConstant.xml)

Булева константа, используемая в графе визуального шейдера.

Имеет только один выходной порт и не имеет входов.
Переведено в `bool` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-cec4dae9144fb3"></a>

### `constant`

Тип `bool` · Запись `set_constant` · Чтение `get_constant` · По умолчанию `false`

Булева константа, представляющая состояние этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-ac3ccc08e582ab"></a>

### `set_constant(constant: bool) → void`

[visual_shader_nodes.cpp, строка 327](../source/modules/da1c5bf4357422.html#f55)

Записывает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4bf0e147e8b78"></a>

### `get_constant() → bool`

[visual_shader_nodes.cpp, строка 335](../source/modules/da1c5bf4357422.html#f56)

Возвращает значение свойства `constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
