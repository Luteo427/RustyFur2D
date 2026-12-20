# GrooveJoint2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Joint2D](type-Joint2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GrooveJoint2D.xml)

Физический шарнир, ограничивающий движение двух двумерных физических тел фиксированной осью.

Физическое сочленение, ограничивающее движение двух 2D физических тел фиксированной осью. Например, [StaticBody2D](type-StaticBody2D.md), представляющий основание поршня, может быть присоединен к [RigidBody2D](type-RigidBody2D.md), представляющему головку поршня, двигаясь вверх и вниз.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-2c53e693e40906"></a>

### `initial_offset`

Тип `float` · Запись `set_initial_offset` · Чтение `get_initial_offset` · По умолчанию `25.0`

Начальное положение привязки тела B определяется началом координат сочленения и локальным смещением `initial_offset` вдоль оси Y сочленения (вдоль канавки).

<a id="entry-6de1d0feaf835e"></a>

### `length`

Тип `float` · Запись `set_length` · Чтение `get_length` · По умолчанию `50.0`

Длина канавки. Канавка идет от начала соединения по направлению к `length` вдоль локальной оси Y соединения.

## Дополнительные методы в дампе Windows

<a id="entry-6a8f26fdeed76b"></a>

### `set_length(length: float) → void`

[groove_joint_2d.cpp, строка 66](../source/scene/87d681a3b24607.html#f2)

Записывает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2d4512ae953b4"></a>

### `get_length() → float`

[groove_joint_2d.cpp, строка 71](../source/scene/87d681a3b24607.html#f3)

Возвращает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a50f91fb754bd"></a>

### `set_initial_offset(offset: float) → void`

[groove_joint_2d.cpp, строка 75](../source/scene/87d681a3b24607.html#f4)

Записывает значение свойства `initial_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ef2344dfd4502"></a>

### `get_initial_offset() → float`

[groove_joint_2d.cpp, строка 80](../source/scene/87d681a3b24607.html#f5)

Возвращает значение свойства `initial_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/joints/groove_joint_2d.cpp](../source/scene/87d681a3b24607.html)
