# VisualShaderNodeCubemap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeCubemap.xml)

Узел [Cubemap](type-Cubemap.md) для использования в графе визуального шейдера.

Переводится в `texture(cubemap, vec3)` на языке шейдеров. Возвращает вектор цвета и альфа-канал как скаляр.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7e03ac52fd7b8b"></a>

### `cube_map`

Тип `TextureLayered` · Запись `set_cube_map` · Чтение `get_cube_map`

Текстура [Cubemap](type-Cubemap.md) для выборки при использовании `SOURCE_TEXTURE` в качестве `source`.

<a id="entry-0c60bc7c7da078"></a>

### `source`

Тип `int` · Запись `set_source` · Чтение `get_source` · Перечисление `VisualShaderNodeCubemap.Source` · По умолчанию `0`

Определяет, какой источник следует использовать для выборки.

<a id="entry-7588471c6fa99d"></a>

### `texture_type`

Тип `int` · Запись `set_texture_type` · Чтение `get_texture_type` · Перечисление `VisualShaderNodeCubemap.TextureType` · По умолчанию `0`

Определяет тип данных, предоставляемых исходной текстурой.

## Константы и перечисления

<a id="entry-4f397dc1f0a0b1"></a>

### `SOURCE_TEXTURE`

Значение `0` · Перечисление `Source`

Используйте [Cubemap](type-Cubemap.md), установленный через `cube_map`. Если он установлен на `source`, порт `samplerCube` игнорируется.

<a id="entry-b70db020dadc58"></a>

### `SOURCE_PORT`

Значение `1` · Перечисление `Source`

Используйте ссылку на сэмплер [Cubemap](type-Cubemap.md), переданную через порт `samplerCube`. Если установлено значение `source`, текстура `cube_map` игнорируется.

<a id="entry-f941cd5e9786ce"></a>

### `SOURCE_MAX`

Значение `2` · Перечисление `Source`

Представляет размер перечисления `Source`.

<a id="entry-3f61f9a7dc77ee"></a>

### `TYPE_DATA`

Значение `0` · Перечисление `TextureType`

Никаких подсказок в единое заявление не добавляется.

<a id="entry-d809cf422f6f43"></a>

### `TYPE_COLOR`

Значение `1` · Перечисление `TextureType`

Добавляет `source_color` в качестве подсказки к объявлению униформы для корректного преобразования из нелинейного кодирования sRGB в линейное кодирование.

<a id="entry-362cc7f4dfe67a"></a>

### `TYPE_NORMAL_MAP`

Значение `2` · Перечисление `TextureType`

Добавляет `hint_normal` в качестве подсказки к объявлению uniform, которое внутренне преобразует текстуру для правильного использования в качестве карты нормалей.

<a id="entry-5ca9c4d5435dd7"></a>

### `TYPE_MAX`

Значение `3` · Перечисление `TextureType`

Представляет размер перечисления `TextureType`.

## Дополнительные методы в дампе Windows

<a id="entry-b66cb6359bf4db"></a>

### `set_source(value: enum::VisualShaderNodeCubemap.Source) → void`

[visual_shader_nodes.cpp, строка 1573](../source/modules/da1c5bf4357422.html#f222)

Записывает значение свойства `source`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4d076c95c449d3"></a>

### `get_source() → enum::VisualShaderNodeCubemap.Source`

[visual_shader_nodes.cpp, строка 1582](../source/modules/da1c5bf4357422.html#f223)

Возвращает значение свойства `source`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-93a831a887d3eb"></a>

### `set_cube_map(value: TextureLayered) → void`

[visual_shader_nodes.cpp, строка 1586](../source/modules/da1c5bf4357422.html#f224)

Записывает значение свойства `cube_map`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4be201d91eab1"></a>

### `get_cube_map() → TextureLayered`

[visual_shader_nodes.cpp, строка 1591](../source/modules/da1c5bf4357422.html#f225)

Возвращает значение свойства `cube_map`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-55d045a96d52b2"></a>

### `set_texture_type(value: enum::VisualShaderNodeCubemap.TextureType) → void`

[visual_shader_nodes.cpp, строка 1595](../source/modules/da1c5bf4357422.html#f226)

Записывает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0ac79f7bc23565"></a>

### `get_texture_type() → enum::VisualShaderNodeCubemap.TextureType`

[visual_shader_nodes.cpp, строка 1604](../source/modules/da1c5bf4357422.html#f227)

Возвращает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.compat.inc](../source/modules/ef58942eb2c510.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
