# VisualShaderNodeTextureParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTextureParameter.xml)

Выполняет равномерный поиск текстуры в графе визуального шейдера.

Выполняет операцию поиска по текстуре, предоставленной в качестве единой для шейдера.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-ab6034703ee13c"></a>

### `color_default`

Тип `int` · Запись `set_color_default` · Чтение `get_color_default` · Перечисление `VisualShaderNodeTextureParameter.ColorDefault` · По умолчанию `0`

Устанавливает цвет по умолчанию, если униформе не назначена текстура.

<a id="entry-7c982369afb62a"></a>

### `texture_filter`

Тип `int` · Запись `set_texture_filter` · Чтение `get_texture_filter` · Перечисление `VisualShaderNodeTextureParameter.TextureFilter` · По умолчанию `0`

Устанавливает режим фильтрации текстур.

<a id="entry-f8fe227b6a1cd5"></a>

### `texture_repeat`

Тип `int` · Запись `set_texture_repeat` · Чтение `get_texture_repeat` · Перечисление `VisualShaderNodeTextureParameter.TextureRepeat` · По умолчанию `0`

Устанавливает режим повторения текстуры.

<a id="entry-cef5c619f3e24c"></a>

### `texture_source`

Тип `int` · Запись `set_texture_source` · Чтение `get_texture_source` · Перечисление `VisualShaderNodeTextureParameter.TextureSource` · По умолчанию `0`

Устанавливает режим источника текстуры. Используется для чтения с экрана, глубины или текстуры normal_roughness.

<a id="entry-7588471c6fa99d"></a>

### `texture_type`

Тип `int` · Запись `set_texture_type` · Чтение `get_texture_type` · Перечисление `VisualShaderNodeTextureParameter.TextureType` · По умолчанию `0`

Определяет тип данных, предоставляемых исходной текстурой.

## Константы и перечисления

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

<a id="entry-582a1df59637fe"></a>

### `TYPE_ANISOTROPY`

Значение `3` · Перечисление `TextureType`

Добавляет `hint_anisotropy` в качестве подсказки к объявлению uniform для использования в flowmap.

<a id="entry-5ca9c4d5435dd7"></a>

### `TYPE_MAX`

Значение `4` · Перечисление `TextureType`

Представляет размер перечисления `TextureType`.

<a id="entry-44302355079b24"></a>

### `COLOR_DEFAULT_WHITE`

Значение `0` · Перечисление `ColorDefault`

По умолчанию используется полностью непрозрачный белый цвет.

<a id="entry-d4e0ead94c4838"></a>

### `COLOR_DEFAULT_BLACK`

Значение `1` · Перечисление `ColorDefault`

По умолчанию используется полностью непрозрачный черный цвет.

<a id="entry-c78c27e1b76142"></a>

### `COLOR_DEFAULT_TRANSPARENT`

Значение `2` · Перечисление `ColorDefault`

По умолчанию используется полностью прозрачный черный цвет.

<a id="entry-3bba52dcfdd0f1"></a>

### `COLOR_DEFAULT_MAX`

Значение `3` · Перечисление `ColorDefault`

Представляет размер перечисления `ColorDefault`.

<a id="entry-f3dbaee6289f56"></a>

### `FILTER_DEFAULT`

Значение `0` · Перечисление `TextureFilter`

Выбрать текстуру, используя фильтр, определяемый узлом, к которому прикреплен этот шейдер.

<a id="entry-b198225e6f2691"></a>

### `FILTER_NEAREST`

Значение `1` · Перечисление `TextureFilter`

Фильтр текстуры считывает только ближайший пиксель. Это делает текстуру пикселизированной вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-870f326d04db5b"></a>

### `FILTER_LINEAR`

Значение `2` · Перечисление `TextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя. Это делает текстуру гладкой вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-e3ae20fabbcbd5"></a>

### `FILTER_NEAREST_MIPMAP`

Значение `3` · Перечисление `TextureFilter`

Фильтр текстуры считывает данные с ближайшего пикселя и смешивает данные между двумя ближайшими mip-картами (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. 
Используйте это для текстур, не являющихся пиксельным искусством, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-2a1ea2d34bafdb"></a>

### `FILTER_LINEAR_MIPMAP`

Значение `4` · Перечисление `TextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и ближайшие 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру гладкой вблизи и гладкой на расстоянии. 
Используйте это для текстур непиксельной графики, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-d949c93d420e66"></a>

### `FILTER_NEAREST_MIPMAP_ANISOTROPIC`

Значение `5` · Перечисление `TextureFilter`

Фильтр текстур считывает данные из ближайшего пикселя и смешивает две MIP-карты (или использует ближайшее MIP-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`) на основе угла между поверхностью и изображением камеры. Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. Анизотропная фильтрация улучшает качество текстуры на поверхностях, которые находятся почти на одной линии с камерой, но работает немного медленнее. Уровень анизотропной фильтрации можно изменить, настроив `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.
**Примечание:** Этот текстурный фильтр редко бывает полезен в 2D-проектах. `FILTER_NEAREST_MIPMAP` обычно более подходит в этом случае.

<a id="entry-c0d31d9409272b"></a>

### `FILTER_LINEAR_MIPMAP_ANISOTROPIC`

Значение `6` · Перечисление `TextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и смешивает 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`) на основе угла между поверхностью и видом камеры. Это делает текстуру гладкой вблизи и гладкой на расстоянии. Анизотропная фильтрация улучшает качество текстуры на поверхностях, которые почти совпадают с камерой, но немного медленнее. Уровень анизотропной фильтрации можно изменить, настроив `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.
**Примечание:** Этот фильтр текстуры редко полезен в 2D-проектах. `FILTER_LINEAR_MIPMAP` обычно более подходит в этом случае.

<a id="entry-d7b6deb298756e"></a>

### `FILTER_MAX`

Значение `7` · Перечисление `TextureFilter`

Представляет размер перечисления `TextureFilter`.

<a id="entry-37a4b04bb34dfc"></a>

### `REPEAT_DEFAULT`

Значение `0` · Перечисление `TextureRepeat`

Выполняется выборка текстуры с использованием режима повторения, определяемого узлом, к которому прикреплен этот шейдер.

<a id="entry-e94f07769ed8de"></a>

### `REPEAT_ENABLED`

Значение `1` · Перечисление `TextureRepeat`

Текстура будет повторяться нормально.

<a id="entry-9a87069939e60f"></a>

### `REPEAT_DISABLED`

Значение `2` · Перечисление `TextureRepeat`

Текстура не повторяется.

<a id="entry-4e6b78aac9780c"></a>

### `REPEAT_MAX`

Значение `3` · Перечисление `TextureRepeat`

Представляет размер перечисления `TextureRepeat`.

<a id="entry-6305b4688387fc"></a>

### `SOURCE_NONE`

Значение `0` · Перечисление `TextureSource`

Источник текстуры в шейдере не указан.

<a id="entry-ea4726b17f299d"></a>

### `SOURCE_SCREEN`

Значение `1` · Перечисление `TextureSource`

Источником текстуры является текстура экрана, которая захватывает все непрозрачные объекты, нарисованные в этом кадре.

<a id="entry-5c5228a0469e58"></a>

### `SOURCE_DEPTH`

Значение `2` · Перечисление `TextureSource`

Источником текстуры является текстура глубины из предварительного прохода глубины.

<a id="entry-97f612be4b178b"></a>

### `SOURCE_NORMAL_ROUGHNESS`

Значение `3` · Перечисление `TextureSource`

Источником текстуры является буфер нормальной шероховатости (normal-roughness) из предварительного прохода по глубине.

<a id="entry-f941cd5e9786ce"></a>

### `SOURCE_MAX`

Значение `4` · Перечисление `TextureSource`

Представляет размер перечисления `TextureSource`.

## Дополнительные методы в дампе Windows

<a id="entry-70ad713432390e"></a>

### `set_texture_type(type: enum::VisualShaderNodeTextureParameter.TextureType) → void`

[visual_shader_nodes.cpp, строка 6559](../source/modules/da1c5bf4357422.html#f834)

Записывает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5bb2ca4039345b"></a>

### `get_texture_type() → enum::VisualShaderNodeTextureParameter.TextureType`

[visual_shader_nodes.cpp, строка 6568](../source/modules/da1c5bf4357422.html#f835)

Возвращает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ee6c01d14733cb"></a>

### `set_color_default(color: enum::VisualShaderNodeTextureParameter.ColorDefault) → void`

[visual_shader_nodes.cpp, строка 6572](../source/modules/da1c5bf4357422.html#f836)

Записывает значение свойства `color_default`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-14da69c912bd0a"></a>

### `get_color_default() → enum::VisualShaderNodeTextureParameter.ColorDefault`

[visual_shader_nodes.cpp, строка 6581](../source/modules/da1c5bf4357422.html#f837)

Возвращает значение свойства `color_default`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9bfa24daf47164"></a>

### `set_texture_filter(filter: enum::VisualShaderNodeTextureParameter.TextureFilter) → void`

[visual_shader_nodes.cpp, строка 6585](../source/modules/da1c5bf4357422.html#f838)

Записывает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e8ad7f729dad1"></a>

### `get_texture_filter() → enum::VisualShaderNodeTextureParameter.TextureFilter`

[visual_shader_nodes.cpp, строка 6594](../source/modules/da1c5bf4357422.html#f839)

Возвращает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4be82783999e69"></a>

### `set_texture_repeat(repeat: enum::VisualShaderNodeTextureParameter.TextureRepeat) → void`

[visual_shader_nodes.cpp, строка 6598](../source/modules/da1c5bf4357422.html#f840)

Записывает значение свойства `texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fbfd9972bc745"></a>

### `get_texture_repeat() → enum::VisualShaderNodeTextureParameter.TextureRepeat`

[visual_shader_nodes.cpp, строка 6607](../source/modules/da1c5bf4357422.html#f841)

Возвращает значение свойства `texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c702e9fa2e33d9"></a>

### `set_texture_source(source: enum::VisualShaderNodeTextureParameter.TextureSource) → void`

[visual_shader_nodes.cpp, строка 6611](../source/modules/da1c5bf4357422.html#f842)

Записывает значение свойства `texture_source`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6b83194caf2caf"></a>

### `get_texture_source() → enum::VisualShaderNodeTextureParameter.TextureSource`

[visual_shader_nodes.cpp, строка 6620](../source/modules/da1c5bf4357422.html#f843)

Возвращает значение свойства `texture_source`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
