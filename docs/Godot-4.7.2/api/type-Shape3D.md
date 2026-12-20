# Shape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Shape3D.xml)

Абстрактный базовый класс для трехмерных фигур, используемых для физических столкновений.

Абстрактный базовый класс для всех 3D-фигур, предназначенный для использования в физике.
**Производительность:** Примитивные формы, особенно [SphereShape3D](type-SphereShape3D.md), быстро проверяются на столкновения. [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) и [HeightMapShape3D](type-HeightMapShape3D.md) медленнее, а [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) — самый медленный.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)

## Методы

<a id="entry-7eced4a4a3863c"></a>

### `get_debug_mesh() → ArrayMesh`

[shape_3d.cpp, строка 101](../source/scene/094f218ef736a0.html#f9)

Возвращает [ArrayMesh](type-ArrayMesh.md), используемый для отрисовки отладочного столкновения для этого [Shape3D](type-Shape3D.md).

## Свойства

<a id="entry-c905b684c4f70e"></a>

### `custom_solver_bias`

Тип `float` · Запись `set_custom_solver_bias` · Чтение `get_custom_solver_bias` · По умолчанию `0.0`

Пользовательское смещение решателя формы. Определяет, насколько тела реагируют, чтобы обеспечить разделение контактов, когда задействована эта форма.
Если установлено значение `0`, используется значение по умолчанию из `ProjectSettings.physics/3d/solver/default_contact_bias`.
**Примечание:** `custom_solver_bias` действует только при использовании GodotPhysics3D. Он не оказывает эффекта при использовании Jolt Physics.

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.04`

Граница столкновения для формы. Это не используется в Godot Physics.
Граница столкновения позволяет повысить эффективность обнаружения столкновений, добавляя дополнительную оболочку вокруг форм. Алгоритмы столкновений становятся более затратными, когда объекты перекрываются больше, чем их граница, поэтому более высокое значение границ лучше для производительности, за счет точности вокруг краев, поскольку это делает их менее острыми.

## Дополнительные методы в дампе Windows

<a id="entry-550263db37e616"></a>

### `set_custom_solver_bias(bias: float) → void`

[shape_3d.cpp, строка 51](../source/scene/094f218ef736a0.html#f1)

Записывает значение свойства `custom_solver_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a87b6446efa5c9"></a>

### `get_custom_solver_bias() → float`

[shape_3d.cpp, строка 56](../source/scene/094f218ef736a0.html#f2)

Возвращает значение свойства `custom_solver_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[shape_3d.cpp, строка 64](../source/scene/094f218ef736a0.html#f4)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[shape_3d.cpp, строка 60](../source/scene/094f218ef736a0.html#f3)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/shape_3d.cpp](../source/scene/094f218ef736a0.html)
- [scene/resources/3d/shape_3d.h](../source/scene/938c8478312015.html)
