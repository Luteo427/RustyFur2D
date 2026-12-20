# Texture2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Texture2D.xml)

Текстура для 2D и 3D.

Текстура работает путем регистрации изображения в видеооборудовании, которое затем может использоваться в 3D-моделях или 2D [Sprite2D](type-Sprite2D.md) или GUI [Control](type-Control.md).
Текстуры часто создаются путем загрузки их из файла. См. `@GDScript.load`.
[Texture2D](type-Texture2D.md) является базой для других ресурсов. Его нельзя использовать напрямую.
**Примечание:** Максимальный размер текстуры составляет 16384×16384 пикселей из-за ограничений графического оборудования. Большие текстуры могут не импортироваться.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-3d5d94667db4db"></a>

### `_draw(to_canvas_item: RID, pos: Vector2, modulate: Color, transpose: bool) → void`

Модификаторы `virtual const`

Вызывается, когда запрашивается отрисовка всего [Texture2D](type-Texture2D.md) поверх [CanvasItem](type-CanvasItem.md) со смещением в левом верхнем углу, указанным в `pos`. `modulate` указывает множитель для отрисовываемых цветов, а `transpose` указывает, следует ли выполнять отрисовку в порядке столбцов вместо порядка строк (что приводит к повороту на 90 градусов по часовой стрелке).
**Примечание:** Это используется только в 2D-рендеринге, а не в 3D.

<a id="entry-24ee8db1f5e296"></a>

### `_draw_rect(to_canvas_item: RID, rect: Rect2, tile: bool, modulate: Color, transpose: bool) → void`

Модификаторы `virtual const`

Вызывается, когда [Texture2D](type-Texture2D.md) запрашивается для рисования на указанном `rect` [CanvasItem](type-CanvasItem.md). `modulate` указывает множитель для рисуемых цветов, а `transpose` указывает, должно ли рисование выполняться в порядке столбцов вместо порядка строк (что приводит к повороту на 90 градусов по часовой стрелке).
**Примечание:** Это используется только в 2D-рендеринге, а не в 3D.

<a id="entry-bfb296632cfec6"></a>

### `_draw_rect_region(to_canvas_item: RID, rect: Rect2, src_rect: Rect2, modulate: Color, transpose: bool, clip_uv: bool) → void`

Модификаторы `virtual const`

Вызывается, когда часть [Texture2D](type-Texture2D.md), указанная координатами `src_rect`, запрашивается для рисования на указанном `rect` [CanvasItem](type-CanvasItem.md). `modulate` указывает множитель для рисуемых цветов, а `transpose` указывает, должно ли рисование выполняться в порядке столбцов вместо порядка строк (что приводит к повороту на 90 градусов по часовой стрелке).
**Примечание:** Это используется только в 2D-рендеринге, а не в 3D.

<a id="entry-f0340179214d78"></a>

### `_get_format() → int`

Модификаторы `virtual const`

Перечисление результата `Image.Format`

Вызывается при вызове `get_format`.

<a id="entry-b40c9f9c54f199"></a>

### `_get_height() → int`

Модификаторы `virtual required const`

Вызывается при запросе высоты [Texture2D](type-Texture2D.md).

<a id="entry-d83686d90ddeae"></a>

### `_get_image() → Image`

Модификаторы `virtual const`

Вызывается при вызове `get_image`.

<a id="entry-c5675a1c656f5a"></a>

### `_get_mipmap_count() → int`

Модификаторы `virtual const`

Вызывается при вызове `get_mipmap_count`.

<a id="entry-2d2c834c3161d7"></a>

### `_get_width() → int`

Модификаторы `virtual required const`

Вызывается при запросе ширины [Texture2D](type-Texture2D.md).

<a id="entry-1416db4541c578"></a>

### `_has_alpha() → bool`

Модификаторы `virtual const`

Вызывается при запросе наличия альфа-канала в [Texture2D](type-Texture2D.md).

<a id="entry-9f76a6f290d84f"></a>

### `_has_mipmaps() → bool`

Модификаторы `virtual const`

Вызывается при вызове `has_mipmaps`.

<a id="entry-09978f9e1a91e3"></a>

### `_is_pixel_opaque(x: int, y: int) → bool`

Модификаторы `virtual const`

Вызывается, когда запрашивается непрозрачное состояние пикселя в [Texture2D](type-Texture2D.md) в указанной позиции `(x, y)`.

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[texture.cpp, строка 116](../source/scene/7c01a5400c2180.html#f13)

Модификаторы `const`

Создайте замещающую версию этого ресурса ([PlaceholderTexture2D](type-PlaceholderTexture2D.md)).

<a id="entry-21e61566c9c5fa"></a>

### `draw(canvas_item: RID, position: Vector2, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false) → void`

[texture.cpp, строка 89](../source/scene/7c01a5400c2180.html#f9)

Модификаторы `const`

Рисует текстуру, используя [CanvasItem](type-CanvasItem.md) с API [RenderingServer](type-RenderingServer.md) в указанной `position`.

<a id="entry-062d85a84cebd6"></a>

### `draw_rect(canvas_item: RID, rect: Rect2, tile: bool, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false) → void`

[texture.cpp, строка 96](../source/scene/7c01a5400c2180.html#f10)

Модификаторы `const`

Рисует текстуру, используя [CanvasItem](type-CanvasItem.md) с API [RenderingServer](type-RenderingServer.md).

<a id="entry-42c7f2a40060b7"></a>

### `draw_rect_region(canvas_item: RID, rect: Rect2, src_rect: Rect2, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false, clip_uv: bool = true) → void`

[texture.cpp, строка 103](../source/scene/7c01a5400c2180.html#f11)

Модификаторы `const`

Рисует часть текстуры, используя [CanvasItem](type-CanvasItem.md) с API [RenderingServer](type-RenderingServer.md).

<a id="entry-3701044955c5db"></a>

### `get_format() → int`

[texture.cpp, строка 43](../source/scene/7c01a5400c2180.html#f1)

Модификаторы `const`

Перечисление результата `Image.Format`

Возвращает формат изображения текстуры.

<a id="entry-10d4e9f1e9d273"></a>

### `get_height() → int`

[texture.cpp, строка 67](../source/scene/7c01a5400c2180.html#f5)

Модификаторы `const`

Возвращает высоту текстуры в пикселях.

<a id="entry-e772824cf6dedf"></a>

### `get_image() → Image`

[texture.cpp, строка 37](../source/scene/7c01a5400c2180.html#f0)

Модификаторы `const`

Возвращает [Image](type-Image.md), являющийся копией данных из этого [Texture2D](type-Texture2D.md) (каждый раз создается новый [Image](type-Image.md)). К [Image](type-Image.md) можно получать доступ и управлять ими напрямую.
**Примечание:** Это вернет `null`, если этот [Texture2D](type-Texture2D.md) недействителен.
**Примечание:** Это извлечет данные текстуры из графического процессора, что может вызвать проблемы с производительностью при чрезмерном использовании. Избегайте вызова `get_image` в каждом кадре, особенно на больших текстурах.

<a id="entry-8fad3f54d7ab5c"></a>

### `get_mipmap_count() → int`

[texture.cpp, строка 49](../source/scene/7c01a5400c2180.html#f2)

Модификаторы `const`

Возвращает количество mip-карт текстуры.

<a id="entry-083eaa2c80d1a6"></a>

### `get_size() → Vector2`

[texture.cpp, строка 73](../source/scene/7c01a5400c2180.html#f6)

Модификаторы `const`

Возвращает размер текстуры в пикселях.

<a id="entry-6672526777e3a5"></a>

### `get_width() → int`

[texture.cpp, строка 61](../source/scene/7c01a5400c2180.html#f4)

Модификаторы `const`

Возвращает ширину текстуры в пикселях.

<a id="entry-4a9e25a933852c"></a>

### `has_alpha() → bool`

[texture.cpp, строка 83](../source/scene/7c01a5400c2180.html#f8)

Модификаторы `const`

Возвращает `true`, если у этого [Texture2D](type-Texture2D.md) есть альфа-канал.

<a id="entry-184fbb7ef107d8"></a>

### `has_mipmaps() → bool`

[texture.cpp, строка 55](../source/scene/7c01a5400c2180.html#f3)

Модификаторы `const`

Возвращает `true`, если текстура имеет mip-карты.

## Реализация в исходниках

- [scene/resources/texture.cpp](../source/scene/7c01a5400c2180.html)
- [scene/resources/texture.h](../source/scene/b94d19129590af.html)
