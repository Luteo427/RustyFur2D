# CollisionShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CollisionShape3D.xml)

Узел, который предоставляет [Shape3D](type-Shape3D.md) родительскому элементу [CollisionObject3D](type-CollisionObject3D.md).

Узел, который предоставляет [Shape3D](type-Shape3D.md) родительскому объекту [CollisionObject3D](type-CollisionObject3D.md) и позволяет его редактировать. Это может придать форму обнаружения объекту [Area3D](type-Area3D.md) или превратить [PhysicsBody3D](type-PhysicsBody3D.md) в твердый объект.
**Предупреждение:** Неравномерно масштабированный [CollisionShape3D](type-CollisionShape3D.md), скорее всего, будет вести себя не так, как ожидается. Убедитесь, что его масштаб одинаков по всем осям, и вместо этого отрегулируйте ресурс `shape`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-5d4068cf8eaea7"></a>

### `make_convex_from_siblings() → void`

[collision_shape_3d.cpp, строка 43](../source/scene/1478d3a16f2f88.html#f0)

Устанавливает форму формы столкновения на основе всех ее выпуклых родственных геометрий [MeshInstance3D](type-MeshInstance3D.md).

<a id="entry-cf11d386857320"></a>

### `resource_changed(resource: Resource) → void`

[collision_shape_3d.cpp, строка 121](../source/scene/1478d3a16f2f88.html#f3)

Этот метод ничего не даёт.

**deprecated** Вместо этого используйте `Resource.changed`.

## Свойства

<a id="entry-44a05066096f2a"></a>

### `debug_color`

Тип `Color` · Запись `set_debug_color` · Чтение `get_debug_color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет формы столкновения, отображаемый в редакторе или в запущенном проекте, если **Отладка > Видимые формы столкновения** отмечены в верхней части редактора.
**Примечание:** Значение по умолчанию — `ProjectSettings.debug/shapes/collision/shape_color`. Значение `Color(0, 0, 0, 0)`, задокументированное здесь, является заполнителем, а не фактическим цветом отладки по умолчанию.

<a id="entry-583ec33121bde0"></a>

### `debug_fill`

Тип `bool` · Запись `set_enable_debug_fill` · Чтение `get_enable_debug_fill` · По умолчанию `true`

Если `true`, при отображении фигуры в дополнение к ее каркасу будет отображаться сплошной цвет заливки.

<a id="entry-a218a0afde8182"></a>

### `disabled`

Тип `bool` · Запись `set_disabled` · Чтение `is_disabled` · По умолчанию `false` · keywords `enabled`

Отключенная форма столкновения не имеет эффекта в мире. Это свойство должно быть изменено с помощью `Object.set_deferred`.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Shape3D` · Запись `set_shape` · Чтение `get_shape`

Фактическая форма, принадлежащая этой форме столкновения.

## Дополнительные методы в дампе Windows

<a id="entry-f1028c14c0e684"></a>

### `set_shape(shape: Shape3D) → void`

[collision_shape_3d.cpp, строка 192](../source/scene/1478d3a16f2f88.html#f6)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49af4a9f5d2411"></a>

### `get_shape() → Shape3D`

[collision_shape_3d.cpp, строка 234](../source/scene/1478d3a16f2f88.html#f7)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b24db80f00a926"></a>

### `set_disabled(enable: bool) → void`

[collision_shape_3d.cpp, строка 238](../source/scene/1478d3a16f2f88.html#f8)

Записывает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dc6c846019ff8"></a>

### `is_disabled() → bool`

[collision_shape_3d.cpp, строка 246](../source/scene/1478d3a16f2f88.html#f9)

Возвращает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8c6a7985d77c7"></a>

### `set_debug_color(color: Color) → void`

[collision_shape_3d.cpp, строка 255](../source/scene/1478d3a16f2f88.html#f11)

Записывает значение свойства `debug_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adced7c431bbbf"></a>

### `get_debug_color() → Color`

[collision_shape_3d.cpp, строка 267](../source/scene/1478d3a16f2f88.html#f12)

Возвращает значение свойства `debug_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2cf11b49615ac"></a>

### `set_enable_debug_fill(enable: bool) → void`

Записывает значение свойства `debug_fill`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c4b4ebbb8858d"></a>

### `get_enable_debug_fill() → bool`

Возвращает значение свойства `debug_fill`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/collision_shape_3d.cpp](../source/scene/1478d3a16f2f88.html)
