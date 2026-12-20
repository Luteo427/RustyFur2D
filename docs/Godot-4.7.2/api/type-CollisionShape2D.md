# CollisionShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CollisionShape2D.xml)

Узел, который предоставляет [Shape2D](type-Shape2D.md) родительскому [CollisionObject2D](type-CollisionObject2D.md).

Узел, который передает объект [Shape2D](type-Shape2D.md) родительскому объекту [CollisionObject2D](type-CollisionObject2D.md) и позволяет его редактировать. Это может придать объекту [Area2D](type-Area2D.md) форму обнаружения или превратить объект [PhysicsBody2D](type-PhysicsBody2D.md) в твердый объект.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [2D Pong Demo](https://godotengine.org/asset-library/asset/2728)
- [2D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2719)

## Свойства

<a id="entry-44a05066096f2a"></a>

### `debug_color`

Тип `Color` · Запись `set_debug_color` · Чтение `get_debug_color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет формы столкновения, отображаемый в редакторе или в запущенном проекте, если **Отладка > Видимые формы столкновения** отмечены в верхней части редактора.
**Примечание:** Значение по умолчанию — `ProjectSettings.debug/shapes/collision/shape_color`. Значение `Color(0, 0, 0, 0)`, задокументированное здесь, является заполнителем, а не фактическим цветом отладки по умолчанию.

<a id="entry-a218a0afde8182"></a>

### `disabled`

Тип `bool` · Запись `set_disabled` · Чтение `is_disabled` · По умолчанию `false` · keywords `enabled`

Отключенная форма столкновения не имеет эффекта в мире. Это свойство должно быть изменено с помощью `Object.set_deferred`.

<a id="entry-42aab37e900d52"></a>

### `one_way_collision`

Тип `bool` · Запись `set_one_way_collision` · Чтение `is_one_way_collision_enabled` · По умолчанию `false`

Определяет, должна ли эта форма столкновения обнаруживать столкновение только с одной стороны (сверху или снизу).
**Примечание:** Это свойство не действует, если этот [CollisionShape2D](type-CollisionShape2D.md) является дочерним узлом узла [Area2D](type-Area2D.md).
**Примечание:** Направление одностороннего столкновения можно настроить, установив `one_way_collision_direction`.

<a id="entry-70c9e813d2acbd"></a>

### `one_way_collision_direction`

Тип `Vector2` · Запись `set_one_way_collision_direction` · Чтение `get_one_way_collision_direction` · По умолчанию `Vector2(0, 1)`

Направление, используемое при одностороннем столкновении.

<a id="entry-9ff3670ec8d37c"></a>

### `one_way_collision_margin`

Тип `float` · Запись `set_one_way_collision_margin` · Чтение `get_one_way_collision_margin` · По умолчанию `1.0`

Поле, используемое для одностороннего столкновения (в пикселях). Более высокие значения сделают форму толще и лучше подходят для коллайдеров, которые входят в форму с высокой скоростью.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Shape2D` · Запись `set_shape` · Чтение `get_shape`

Фактическая форма, принадлежащая этой форме столкновения.

## Дополнительные методы в дампе Windows

<a id="entry-33712281084eb5"></a>

### `set_shape(shape: Shape2D) → void`

[collision_shape_2d.cpp, строка 141](../source/scene/b07f10570f29de.html#f3)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8204a943bb76f"></a>

### `get_shape() → Shape2D`

[collision_shape_2d.cpp, строка 165](../source/scene/b07f10570f29de.html#f4)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-492fc9850a60ff"></a>

### `set_disabled(disabled: bool) → void`

[collision_shape_2d.cpp, строка 200](../source/scene/b07f10570f29de.html#f7)

Записывает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dc6c846019ff8"></a>

### `is_disabled() → bool`

[collision_shape_2d.cpp, строка 208](../source/scene/b07f10570f29de.html#f8)

Возвращает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb20969e1b86a6"></a>

### `set_one_way_collision(enabled: bool) → void`

[collision_shape_2d.cpp, строка 212](../source/scene/b07f10570f29de.html#f9)

Записывает значение свойства `one_way_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5c2783d113c6a"></a>

### `is_one_way_collision_enabled() → bool`

[collision_shape_2d.cpp, строка 221](../source/scene/b07f10570f29de.html#f10)

Возвращает значение свойства `one_way_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-810fa7b4e77f53"></a>

### `set_one_way_collision_margin(margin: float) → void`

[collision_shape_2d.cpp, строка 225](../source/scene/b07f10570f29de.html#f11)

Записывает значение свойства `one_way_collision_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ecfc1c9264f98c"></a>

### `get_one_way_collision_margin() → float`

[collision_shape_2d.cpp, строка 232](../source/scene/b07f10570f29de.html#f12)

Возвращает значение свойства `one_way_collision_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ecd7462b256506"></a>

### `set_one_way_collision_direction(direction: Vector2) → void`

[collision_shape_2d.cpp, строка 236](../source/scene/b07f10570f29de.html#f13)

Записывает значение свойства `one_way_collision_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f7c78ab3ace3a"></a>

### `get_one_way_collision_direction() → Vector2`

[collision_shape_2d.cpp, строка 248](../source/scene/b07f10570f29de.html#f14)

Возвращает значение свойства `one_way_collision_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8c6a7985d77c7"></a>

### `set_debug_color(color: Color) → void`

[collision_shape_2d.cpp, строка 257](../source/scene/b07f10570f29de.html#f16)

Записывает значение свойства `debug_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adced7c431bbbf"></a>

### `get_debug_color() → Color`

[collision_shape_2d.cpp, строка 266](../source/scene/b07f10570f29de.html#f17)

Возвращает значение свойства `debug_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/collision_shape_2d.cpp](../source/scene/b07f10570f29de.html)
