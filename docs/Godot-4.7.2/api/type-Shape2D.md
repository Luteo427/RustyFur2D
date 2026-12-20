# Shape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Shape2D.xml)

Абстрактный базовый класс для двумерных фигур, используемых для физических столкновений.

Абстрактный базовый класс для всех 2D-фигур, предназначенный для использования в физике.
**Производительность:** Примитивные формы, особенно [CircleShape2D](type-CircleShape2D.md), быстро проверяют столкновения. [ConvexPolygonShape2D](type-ConvexPolygonShape2D.md) медленнее, а [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) — самый медленный.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)

## Методы

<a id="entry-89a3210b7e17f0"></a>

### `collide(local_xform: Transform2D, with_shape: Shape2D, shape_xform: Transform2D) → bool`

[shape_2d.cpp, строка 56](../source/scene/f2d0ff55033432.html#f4)

Возвращает `true`, если эта фигура сталкивается с другой.
Для этого метода требуется матрица преобразования для этой фигуры (`local_xform`), фигура для проверки столкновений (`with_shape`) и матрица преобразования этой фигуры (`shape_xform`).

<a id="entry-ca6059d7b9c370"></a>

### `collide_and_get_contacts(local_xform: Transform2D, with_shape: Shape2D, shape_xform: Transform2D) → PackedVector2Array`

[shape_2d.cpp, строка 81](../source/scene/f2d0ff55033432.html#f6)

Возвращает список пар точек контакта, где эта фигура касается с другой.
Если столкновений нет, возвращаемый список пуст. В противном случае возвращаемый список содержит точки контакта, организованные парами, с записями, чередующимися между точками на границе этой фигуры и точками на границе `with_shape`.
Пара столкновений A, и B может использоваться для вычисления нормали столкновения с помощью `(B - A).normalized()` и глубины столкновения с помощью `(B - A).length()`. Эта информация обычно используется для разделения фигур, особенно в решение столкновений.
Для этого метода требуется матрица преобразования для этой фигуры (`local_xform`), фигура для проверки столкновений (`with_shape`) и матрица преобразования этой фигуры (`shape_xform`).

<a id="entry-074f6f216aa2f9"></a>

### `collide_with_motion(local_xform: Transform2D, local_motion: Vector2, with_shape: Shape2D, shape_xform: Transform2D, shape_motion: Vector2) → bool`

[shape_2d.cpp, строка 50](../source/scene/f2d0ff55033432.html#f3)

Возвращает, будет ли эта фигура сталкиваться с другой, если было применено заданное движение.
Для этого метода требуется матрица преобразования для этой фигуры (`local_xform`), движение для проверки на этой фигуре (`local_motion`), фигура для проверки столкновений с (`with_shape`), матрица преобразования этой фигуры (`shape_xform`) и движение для проверки на другом объекте (`shape_motion`).

<a id="entry-5b983a65c4f025"></a>

### `collide_with_motion_and_get_contacts(local_xform: Transform2D, local_motion: Vector2, with_shape: Shape2D, shape_xform: Transform2D, shape_motion: Vector2) → PackedVector2Array`

[shape_2d.cpp, строка 62](../source/scene/f2d0ff55033432.html#f5)

Возвращает список пар точек контакта, где данная фигура соприкоснется с другой, если будет применено заданное движение.
Если бы не было столкновений, возвращаемый список был бы пуст. В противном случае возвращаемый список содержит точки контакта, организованные парами, с записями, чередующимися между точками на границе этой формы и точками на границе `with_shape`.
Пару столкновений A, B можно использовать для расчета нормали столкновения с помощью `(B - A).normalized()`, а глубину столкновения с помощью `(B - A).length()`. Эта информация обычно используется для разделения фигур, особенно в программах решения столкновений.
Для этого метода требуется матрица преобразования для этой формы (`local_xform`), движение для проверки этой формы (`local_motion`), форма для проверки столкновений с ней (`with_shape`), матрица преобразования этой формы (`shape_xform`) и движение для проверки другого объекта (`shape_motion`).

<a id="entry-59f812290f377d"></a>

### `draw(canvas_item: RID, color: Color) → void`

[shape_2d.h, строка 58](../source/scene/4c3f0766b50048.html#f1)

Рисует сплошную фигуру на [CanvasItem](type-CanvasItem.md) с API [RenderingServer](type-RenderingServer.md), заполненную указанным `color`. Точный метод рисования специфичен для каждой фигуры и не может быть настроен.

<a id="entry-7e0472bf397443"></a>

### `get_rect() → Rect2`

[shape_2d.h, строка 59](../source/scene/4c3f0766b50048.html#f2)

Модификаторы `const`

Возвращает [Rect2](type-Rect2.md), представляющий границу фигуры.

## Свойства

<a id="entry-c905b684c4f70e"></a>

### `custom_solver_bias`

Тип `float` · Запись `set_custom_solver_bias` · Чтение `get_custom_solver_bias` · По умолчанию `0.0`

Пользовательское смещение решателя формы. Определяет, насколько тела реагируют, чтобы обеспечить разделение контактов, когда задействована эта форма.
Если установлено значение `0`, используется значение по умолчанию из `ProjectSettings.physics/2d/solver/default_contact_bias`.

## Дополнительные методы в дампе Windows

<a id="entry-550263db37e616"></a>

### `set_custom_solver_bias(bias: float) → void`

[shape_2d.cpp, строка 41](../source/scene/f2d0ff55033432.html#f1)

Записывает значение свойства `custom_solver_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a87b6446efa5c9"></a>

### `get_custom_solver_bias() → float`

[shape_2d.cpp, строка 46](../source/scene/f2d0ff55033432.html#f2)

Возвращает значение свойства `custom_solver_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/shape_2d.cpp](../source/scene/f2d0ff55033432.html)
- [scene/resources/2d/shape_2d.h](../source/scene/4c3f0766b50048.html)
