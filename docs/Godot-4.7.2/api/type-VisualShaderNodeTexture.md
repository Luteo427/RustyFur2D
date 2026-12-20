# VisualShaderNodeTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTexture.xml)

Выполняет поиск 2D-текстуры в графе визуального шейдера.

Выполняет операцию поиска по предоставленной текстуре с поддержкой выбора из нескольких источников текстур.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-0c60bc7c7da078"></a>

### `source`

Тип `int` · Запись `set_source` · Чтение `get_source` · Перечисление `VisualShaderNodeTexture.Source` · По умолчанию `0`

Определяет источник для поиска.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Исходная текстура, если требуется для выбранного `source`.

<a id="entry-7588471c6fa99d"></a>

### `texture_type`

Тип `int` · Запись `set_texture_type` · Чтение `get_texture_type` · Перечисление `VisualShaderNodeTexture.TextureType` · По умолчанию `0`

Указывает тип текстуры, если `source` установлен в `SOURCE_TEXTURE`.

## Константы и перечисления

<a id="entry-4f397dc1f0a0b1"></a>

### `SOURCE_TEXTURE`

Значение `0` · Перечисление `Source`

Используйте текстуру, указанную в качестве аргумента для этой функции.

<a id="entry-ea4726b17f299d"></a>

### `SOURCE_SCREEN`

Значение `1` · Перечисление `Source`

Использовать текстуру текущего окна просмотра в качестве источника.

<a id="entry-49857eaccafb29"></a>

### `SOURCE_2D_TEXTURE`

Значение `2` · Перечисление `Source`

Используйте текстуру из встроенной текстуры этого шейдера (например, текстуру [Sprite2D](type-Sprite2D.md)).

<a id="entry-16265e561bd1a5"></a>

### `SOURCE_2D_NORMAL`

Значение `3` · Перечисление `Source`

Используйте текстуру из встроенной карты нормалей этого шейдера.

<a id="entry-5c5228a0469e58"></a>

### `SOURCE_DEPTH`

Значение `4` · Перечисление `Source`

Использовать текстуру глубины, захваченную во время предварительного прохода глубины. Доступно только при использовании предварительного прохода глубины (т. е. в пространственных шейдерах и в рендерах forward_plus или gl_compatibility).

<a id="entry-b70db020dadc58"></a>

### `SOURCE_PORT`

Значение `5` · Перечисление `Source`

Используйте текстуру, предоставленную во входном порту для этой функции.

<a id="entry-9e1a06359308aa"></a>

### `SOURCE_3D_NORMAL`

Значение `6` · Перечисление `Source`

Использовать нормальный буфер, захваченный во время предварительного прохода глубины. Доступно только при наличии буфера нормальной шероховатости (т. е. в пространственных шейдерах и в рендерере forward_plus).

<a id="entry-6a1324d64e92e2"></a>

### `SOURCE_ROUGHNESS`

Значение `7` · Перечисление `Source`

Использовать буфер шероховатости, захваченный во время предварительного прохода глубины. Доступно только при наличии буфера normal-roughness (т. е. в пространственных (spatial) шейдерах и в рендерере forward_plus).

<a id="entry-f941cd5e9786ce"></a>

### `SOURCE_MAX`

Значение `8` · Перечисление `Source`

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

<a id="entry-a3e84e25f9c3fa"></a>

### `set_source(value: enum::VisualShaderNodeTexture.Source) → void`

[visual_shader_nodes.cpp, строка 914](../source/modules/da1c5bf4357422.html#f138)

Записывает значение свойства `source`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-95f42c05b1eedf"></a>

### `get_source() → enum::VisualShaderNodeTexture.Source`

[visual_shader_nodes.cpp, строка 951](../source/modules/da1c5bf4357422.html#f139)

Возвращает значение свойства `source`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-423298c7e06c15"></a>

### `set_texture(value: Texture2D) → void`

[visual_shader_nodes.cpp, строка 955](../source/modules/da1c5bf4357422.html#f140)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[visual_shader_nodes.cpp, строка 960](../source/modules/da1c5bf4357422.html#f141)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ab192b5ae6fdce"></a>

### `set_texture_type(value: enum::VisualShaderNodeTexture.TextureType) → void`

[visual_shader_nodes.cpp, строка 964](../source/modules/da1c5bf4357422.html#f142)

Записывает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-605999e4b4eb2f"></a>

### `get_texture_type() → enum::VisualShaderNodeTexture.TextureType`

[visual_shader_nodes.cpp, строка 973](../source/modules/da1c5bf4357422.html#f143)

Возвращает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
