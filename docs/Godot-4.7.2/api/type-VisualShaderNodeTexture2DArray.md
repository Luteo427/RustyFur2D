# VisualShaderNodeTexture2DArray

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeSample3D](type-VisualShaderNodeSample3D.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTexture2DArray.xml)

Равномерный массив двумерной текстуры, который будет использоваться в графе визуального шейдера.

Переведено в `uniform sampler2DArray` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-efe919eef1c466"></a>

### `texture_array`

Тип `TextureLayered` · Запись `set_texture_array` · Чтение `get_texture_array`

Массив исходной текстуры. Используется, если `VisualShaderNodeSample3D.source` установлен в `VisualShaderNodeSample3D.SOURCE_TEXTURE`.

## Дополнительные методы в дампе Windows

<a id="entry-105c3da3080e5b"></a>

### `set_texture_array(value: TextureLayered) → void`

[visual_shader_nodes.cpp, строка 1371](../source/modules/da1c5bf4357422.html#f197)

Записывает значение свойства `texture_array`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-36c13481bf140f"></a>

### `get_texture_array() → TextureLayered`

[visual_shader_nodes.cpp, строка 1376](../source/modules/da1c5bf4357422.html#f198)

Возвращает значение свойства `texture_array`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.compat.inc](../source/modules/ef58942eb2c510.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
