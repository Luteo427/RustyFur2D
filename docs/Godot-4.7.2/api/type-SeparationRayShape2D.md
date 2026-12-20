# SeparationRayShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SeparationRayShape2D.xml)

Форма 2D-луча, используемая для физического столкновения, которая пытается отделиться от любого коллайдера.

Форма 2D-луча, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape2D](type-CollisionShape2D.md). Когда [SeparationRayShape2D](type-SeparationRayShape2D.md) сталкивается с объектом, он пытается отделиться от него, перемещая свою конечную точку в точку столкновения. Например, [SeparationRayShape2D](type-SeparationRayShape2D.md) рядом с персонажем может позволить ему мгновенно подняться при касании лестницы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-6de1d0feaf835e"></a>

### `length`

Тип `float` · Запись `set_length` · Чтение `get_length` · По умолчанию `20.0`

Длина луча.

<a id="entry-6d3daa4be05746"></a>

### `slide_on_slope`

Тип `bool` · Запись `set_slide_on_slope` · Чтение `get_slide_on_slope` · По умолчанию `false`

Если `false` (по умолчанию), форма всегда разделяется и возвращает нормаль вдоль своего собственного направления.
Если `true`, форма может возвращать правильную нормаль и разделяться в любом направлении, допуская скользящее движение на склонах.

## Дополнительные методы в дампе Windows

<a id="entry-6a8f26fdeed76b"></a>

### `set_length(length: float) → void`

[separation_ray_shape_2d.cpp, строка 97](../source/scene/a70fb37863bc03.html#f5)

Записывает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2d4512ae953b4"></a>

### `get_length() → float`

[separation_ray_shape_2d.cpp, строка 105](../source/scene/a70fb37863bc03.html#f6)

Возвращает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66bcdd67c71dbe"></a>

### `set_slide_on_slope(active: bool) → void`

[separation_ray_shape_2d.cpp, строка 109](../source/scene/a70fb37863bc03.html#f7)

Записывает значение свойства `slide_on_slope`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e4d6880ebe29b"></a>

### `get_slide_on_slope() → bool`

[separation_ray_shape_2d.cpp, строка 117](../source/scene/a70fb37863bc03.html#f8)

Возвращает значение свойства `slide_on_slope`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/separation_ray_shape_2d.cpp](../source/scene/a70fb37863bc03.html)
