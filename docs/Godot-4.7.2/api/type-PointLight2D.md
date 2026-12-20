# PointLight2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Light2D](type-Light2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PointLight2D.xml)

Позиционный 2D-источник света.

Проливает свет в 2D-среде. Форма этого света определяется текстурой (обычно в оттенках серого).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D lights and shadows](../manual/tutorials/2d/2d_lights_and_shadows.html)

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `0.0`

Высота источника света. Используется с 2D-нормальным отображением. Единицы измерения — пиксели, например, если высота равна 100, то объект будет освещаться на расстоянии 100 пикселей под углом 45° к плоскости.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_texture_offset` · Чтение `get_texture_offset` · По умолчанию `Vector2(0, 0)`

Смещение `texture` источника света.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) используется для создания внешнего вида света.

<a id="entry-222c8d9ecd5573"></a>

### `texture_scale`

Тип `float` · Запись `set_texture_scale` · Чтение `get_texture_scale` · По умолчанию `1.0`

Коэффициент масштабирования `texture`.

## Дополнительные методы в дампе Windows

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[light_2d.cpp, строка 398](../source/scene/e0ff9a16ef4a79.html#f48)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[light_2d.cpp, строка 422](../source/scene/e0ff9a16ef4a79.html#f49)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12cb0b54c94f12"></a>

### `set_texture_offset(texture_offset: Vector2) → void`

[light_2d.cpp, строка 426](../source/scene/e0ff9a16ef4a79.html#f50)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-380058e0591f1f"></a>

### `get_texture_offset() → Vector2`

[light_2d.cpp, строка 432](../source/scene/e0ff9a16ef4a79.html#f51)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23b3daf6c42586"></a>

### `set_texture_scale(texture_scale: float) → void`

[light_2d.cpp, строка 446](../source/scene/e0ff9a16ef4a79.html#f53)

Записывает значение свойства `texture_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4ff875316700e9"></a>

### `get_texture_scale() → float`

[light_2d.cpp, строка 456](../source/scene/e0ff9a16ef4a79.html#f54)

Возвращает значение свойства `texture_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/light_2d.cpp](../source/scene/e0ff9a16ef4a79.html)
