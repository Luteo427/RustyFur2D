# VisualShaderNodeTexture3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeSample3D](type-VisualShaderNodeSample3D.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTexture3D.xml)

Выполняет поиск 3D-текстуры в графе визуального шейдера.

Выполняет операцию поиска по предоставленной текстуре с поддержкой выбора из нескольких источников текстур.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture3D` · Запись `set_texture` · Чтение `get_texture`

Исходная текстура. Используется, если `VisualShaderNodeSample3D.source` установлен в `VisualShaderNodeSample3D.SOURCE_TEXTURE`.

## Дополнительные методы в дампе Windows

<a id="entry-c21f08a1697765"></a>

### `set_texture(value: Texture3D) → void`

[visual_shader_nodes.cpp, строка 1428](../source/modules/da1c5bf4357422.html#f206)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2163b6f85cd157"></a>

### `get_texture() → Texture3D`

[visual_shader_nodes.cpp, строка 1433](../source/modules/da1c5bf4357422.html#f207)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
