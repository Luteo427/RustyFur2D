# WorldBoundaryShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/WorldBoundaryShape2D.xml)

Форма границы двумерного мира (полуплоскость), используемая для физического столкновения.

Двумерная форма границы мира, предназначенная для использования в физике. [WorldBoundaryShape2D](type-WorldBoundaryShape2D.md) работает как бесконечная прямая линия, которая заставляет все физические тела оставаться над ней. Нормаль линии определяет, какое направление считается «выше», и в редакторе меньшая линия над ней представляет это направление. Например, ее можно использовать для бесконечных плоских полов.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-f3d294d029128c"></a>

### `distance`

Тип `float` · Запись `set_distance` · Чтение `get_distance` · По умолчанию `0.0`

Расстояние от начала координат до прямой, выраженное через `normal` (в соответствии с его направлением и величиной). Фактическое абсолютное расстояние от начала координат до прямой можно рассчитать как `abs(distance) / normal.length()`.
В скалярном уравнении прямой `ax + by = d` это `d`, тогда как координаты `(a, b)` представлены свойством `normal`.

<a id="entry-8c4149da875685"></a>

### `normal`

Тип `Vector2` · Запись `set_normal` · Чтение `get_normal` · По умолчанию `Vector2(0, -1)`

Нормаль линии, обычно единичный вектор. Его направление указывает не сталкивающуюся полуплоскость. Может быть любой длины, кроме нуля. По умолчанию `Vector2.UP`.

## Дополнительные методы в дампе Windows

<a id="entry-4b956c7cc45f59"></a>

### `set_normal(normal: Vector2) → void`

[world_boundary_shape_2d.cpp, строка 63](../source/scene/b95b8fca3edad2.html#f2)

Записывает значение свойства `normal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5786ce9ce7ac6b"></a>

### `get_normal() → Vector2`

[world_boundary_shape_2d.cpp, строка 81](../source/scene/b95b8fca3edad2.html#f4)

Возвращает значение свойства `normal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-334eade3062c6c"></a>

### `set_distance(distance: float) → void`

[world_boundary_shape_2d.cpp, строка 73](../source/scene/b95b8fca3edad2.html#f3)

Записывает значение свойства `distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3a92c1c256c3f"></a>

### `get_distance() → float`

[world_boundary_shape_2d.cpp, строка 85](../source/scene/b95b8fca3edad2.html#f5)

Возвращает значение свойства `distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/world_boundary_shape_2d.cpp](../source/scene/b95b8fca3edad2.html)
