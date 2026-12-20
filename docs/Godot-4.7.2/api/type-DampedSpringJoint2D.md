# DampedSpringJoint2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Joint2D](type-Joint2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/DampedSpringJoint2D.xml)

Физический шарнир, соединяющий два двумерных физических тела с помощью пружинообразной силы.

Физический шарнир, соединяющий два 2D физических тела с помощью пружинной силы. Он ведёт себя подобно пружине, которая всегда стремится растянуться до заданной длины.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-a582966b2a2766"></a>

### `damping`

Тип `float` · Запись `set_damping` · Чтение `get_damping` · По умолчанию `1.0`

Коэффициент демпфирования пружинного соединения. Значение между `0` и `1`. Когда два тела движутся в разных направлениях, система пытается снова выровнять их по оси пружины. Высокое значение [dempting member] заставляет прикрепленные тела выравниваться быстрее.

<a id="entry-6de1d0feaf835e"></a>

### `length`

Тип `float` · Запись `set_length` · Чтение `get_length` · По умолчанию `50.0`

Максимальная длина пружинного соединения. Два присоединенных тела не могут растянуть его больше этого значения.

<a id="entry-1e6dec6b1f883f"></a>

### `rest_length`

Тип `float` · Запись `set_rest_length` · Чтение `get_rest_length` · По умолчанию `0.0`

Когда тела, прикрепленные к пружинному соединению, движутся, они растягивают или сжимают его. Соединение всегда пытается изменить размер в сторону этой длины.

<a id="entry-41d8cd8a6605c1"></a>

### `stiffness`

Тип `float` · Запись `set_stiffness` · Чтение `get_stiffness` · По умолчанию `20.0`

Чем выше значение, тем меньше тела, прикрепленные к суставу, будут его деформировать. Сустав прикладывает к телам противодействующую силу, которая является произведением жесткости, умноженной на разницу размеров от его длины покоя.

## Дополнительные методы в дампе Windows

<a id="entry-6a8f26fdeed76b"></a>

### `set_length(length: float) → void`

[damped_spring_joint_2d.cpp, строка 69](../source/scene/9ac134f601435b.html#f2)

Записывает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2d4512ae953b4"></a>

### `get_length() → float`

[damped_spring_joint_2d.cpp, строка 74](../source/scene/9ac134f601435b.html#f3)

Возвращает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-55f0afb4adee40"></a>

### `set_rest_length(rest_length: float) → void`

[damped_spring_joint_2d.cpp, строка 78](../source/scene/9ac134f601435b.html#f4)

Записывает значение свойства `rest_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e7da61d7b9c33"></a>

### `get_rest_length() → float`

[damped_spring_joint_2d.cpp, строка 86](../source/scene/9ac134f601435b.html#f5)

Возвращает значение свойства `rest_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb11f6d5523758"></a>

### `set_stiffness(stiffness: float) → void`

[damped_spring_joint_2d.cpp, строка 90](../source/scene/9ac134f601435b.html#f6)

Записывает значение свойства `stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1ce7bd2e39245"></a>

### `get_stiffness() → float`

[damped_spring_joint_2d.cpp, строка 98](../source/scene/9ac134f601435b.html#f7)

Возвращает значение свойства `stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-007daf192d30dc"></a>

### `set_damping(damping: float) → void`

[damped_spring_joint_2d.cpp, строка 102](../source/scene/9ac134f601435b.html#f8)

Записывает значение свойства `damping`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42541ecf31497f"></a>

### `get_damping() → float`

[damped_spring_joint_2d.cpp, строка 110](../source/scene/9ac134f601435b.html#f9)

Возвращает значение свойства `damping`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/joints/damped_spring_joint_2d.cpp](../source/scene/9ac134f601435b.html)
