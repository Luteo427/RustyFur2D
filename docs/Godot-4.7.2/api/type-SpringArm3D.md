# SpringArm3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpringArm3D.xml)

3D-рейкаст, который динамически перемещает свои дочерние элементы вблизи точки столкновения.

[SpringArm3D](type-SpringArm3D.md) проецирует луч или форму вдоль своей оси Z и перемещает всех своих прямых потомков в точку столкновения с необязательным полем. Это полезно для камер от третьего лица, которые приближаются к игроку, когда он находится в тесном пространстве (вам может потребоваться исключить коллайдер игрока из проверки столкновений [SpringArm3D](type-SpringArm3D.md)).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Third-person camera with spring arm](../manual/tutorials/3d/spring_arm.html)

## Методы

<a id="entry-4673fc086168f1"></a>

### `add_excluded_object(RID: RID) → void`

[spring_arm_3d.cpp, строка 120](../source/scene/8d2d98e437b9d0.html#f10)

Добавляет объект [PhysicsBody3D](type-PhysicsBody3D.md) с заданным [RID](type-RID.md) в список объектов [PhysicsBody3D](type-PhysicsBody3D.md), исключенных из проверки столкновений.

<a id="entry-74dfd857fc1648"></a>

### `clear_excluded_objects() → void`

[spring_arm_3d.cpp, строка 128](../source/scene/8d2d98e437b9d0.html#f12)

Очищает список объектов [PhysicsBody3D](type-PhysicsBody3D.md), исключенных из проверки столкновений.

<a id="entry-b8e3d1b306a736"></a>

### `get_hit_length() → float`

[spring_arm_3d.cpp, строка 132](../source/scene/8d2d98e437b9d0.html#f13)

Возвращает текущую длину пружинного рычага.

<a id="entry-534144f47c4909"></a>

### `remove_excluded_object(RID: RID) → bool`

[spring_arm_3d.cpp, строка 124](../source/scene/8d2d98e437b9d0.html#f11)

Удаляет указанный [RID](type-RID.md) из списка объектов [PhysicsBody3D](type-PhysicsBody3D.md), исключенных из проверки столкновений.

## Свойства

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Слои, относительно которых будет выполняться проверка на столкновение. Дополнительную информацию см. в документации по адресу [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks).

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.01`

При проверке столкновения задается длина кандидата для SpringArm3D.
Затем поле вычитается из этой длины, и перемещение применяется к дочерним объектам SpringArm3D.
Это поле полезно, когда у SpringArm3D есть [Camera3D](type-Camera3D.md) в качестве дочернего узла: без поля [Camera3D](type-Camera3D.md) будет размещено точно в точке столкновения, тогда как с полем [Camera3D](type-Camera3D.md) будет размещено близко к точке столкновения.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Shape3D` · Запись `set_shape` · Чтение `get_shape`

[Shape3D](type-Shape3D.md) для использования в SpringArm3D.
Когда форма задана, SpringArm3D будет отбрасывать [Shape3D](type-Shape3D.md) на свою ось z вместо выполнения отбрасывания луча.

<a id="entry-50b37a69e6fc1a"></a>

### `spring_length`

Тип `float` · Запись `set_length` · Чтение `get_length` · По умолчанию `1.0`

Максимальный размер SpringArm3D. Используется как длина как для луча, так и для приведения формы, используемого внутренне для расчета желаемого положения дочерних узлов SpringArm3D.
Чтобы узнать больше о том, как выполнить приведение формы или луча, обратитесь к документации [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-6a8f26fdeed76b"></a>

### `set_length(length: float) → void`

[spring_arm_3d.cpp, строка 88](../source/scene/8d2d98e437b9d0.html#f3)

Записывает значение свойства `spring_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2d4512ae953b4"></a>

### `get_length() → float`

[spring_arm_3d.cpp, строка 84](../source/scene/8d2d98e437b9d0.html#f2)

Возвращает значение свойства `spring_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f1028c14c0e684"></a>

### `set_shape(shape: Shape3D) → void`

[spring_arm_3d.cpp, строка 96](../source/scene/8d2d98e437b9d0.html#f4)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49af4a9f5d2411"></a>

### `get_shape() → Shape3D`

[spring_arm_3d.cpp, строка 100](../source/scene/8d2d98e437b9d0.html#f5)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[spring_arm_3d.cpp, строка 116](../source/scene/8d2d98e437b9d0.html#f9)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[spring_arm_3d.cpp, строка 112](../source/scene/8d2d98e437b9d0.html#f8)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/3d/physics/spring_arm_3d.cpp](../source/scene/8d2d98e437b9d0.html)
