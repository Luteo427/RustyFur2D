# VisualShaderNodeCurveTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeResizableBase](type-VisualShaderNodeResizableBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeCurveTexture.xml)

Выполняет поиск [CurveTexture](type-CurveTexture.md) в графе визуального шейдера.

Поставляется со встроенным редактором кривых текстур.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `CurveTexture` · Запись `set_texture` · Чтение `get_texture`

Исходная текстура.

## Дополнительные методы в дампе Windows

<a id="entry-d0679e03da6435"></a>

### `set_texture(texture: CurveTexture) → void`

[visual_shader_nodes.cpp, строка 1088](../source/modules/da1c5bf4357422.html#f155)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c1238984114adc"></a>

### `get_texture() → CurveTexture`

[visual_shader_nodes.cpp, строка 1093](../source/modules/da1c5bf4357422.html#f156)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
