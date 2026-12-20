# Bone2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Bone2D.xml)

Соединение, используемое совместно с [Skeleton2D](type-Skeleton2D.md) для управления и анимации других узлов.

Иерархию [Bone2D](type-Bone2D.md) можно привязать к [Skeleton2D](type-Skeleton2D.md) для управления и анимации других узлов [Node2D](type-Node2D.md).
Вы можете использовать узлы [Bone2D](type-Bone2D.md) и [Skeleton2D](type-Skeleton2D.md) для анимации 2D-сеток, созданных с помощью UV-редактора [Polygon2D](type-Polygon2D.md).
У каждой кости есть преобразование `rest`, которое можно сбросить с помощью `apply_rest`. Эти позы покоя относятся к родительской кости.
Если в редакторе вы можете задать позу покоя всего скелета с помощью пункта меню, из кода вам нужно будет перебрать кости, чтобы задать их индивидуальные позы покоя.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-5bc1bc18af1ca1"></a>

### `apply_rest() → void`

[skeleton_2d.cpp, строка 408](../source/scene/a5ab0c9351c2be.html#f11)

Сбрасывает кость в позу покоя. Это эквивалентно установке `Node2D.transform` в `rest`.

<a id="entry-8ce0d0202db91e"></a>

### `get_autocalculate_length_and_angle() → bool`

[skeleton_2d.cpp, строка 463](../source/scene/a5ab0c9351c2be.html#f16)

Модификаторы `const`

Возвращает, будет ли этот [Bone2D](type-Bone2D.md) автоматически вычислять свою длину и угол кости, используя свой первый дочерний узел [Bone2D](type-Bone2D.md), если таковой существует. Если дочерних узлов [Bone2D](type-Bone2D.md) нет, то он не может автоматически вычислить эти значения и выведет предупреждение.

<a id="entry-c586de611f2185"></a>

### `get_bone_angle() → float`

[skeleton_2d.cpp, строка 487](../source/scene/a5ab0c9351c2be.html#f20)

Модификаторы `const`

Возвращает угол кости в [Bone2D](type-Bone2D.md).
**Примечание:** Это отличается от поворота [Bone2D](type-Bone2D.md). Угол кости — это поворот кости, показанный гизмо (gizmo), на который не влияет `Node2D.transform` [Bone2D](type-Bone2D.md).

<a id="entry-c8a3518fffc7a0"></a>

### `get_index_in_skeleton() → int`

[skeleton_2d.cpp, строка 412](../source/scene/a5ab0c9351c2be.html#f12)

Модификаторы `const`

Возвращает индекс узла как часть всего скелета. См. [Skeleton2D](type-Skeleton2D.md).

<a id="entry-1ecba5f6c7be0f"></a>

### `get_length() → float`

[skeleton_2d.cpp, строка 475](../source/scene/a5ab0c9351c2be.html#f18)

Модификаторы `const`

Возвращает длину кости в узле [Bone2D](type-Bone2D.md).

<a id="entry-be13060cfca45a"></a>

### `get_skeleton_rest() → Transform2D`

[skeleton_2d.cpp, строка 400](../source/scene/a5ab0c9351c2be.html#f10)

Модификаторы `const`

Возвращает `rest` [Transform2D](type-Transform2D.md) узла, если у него нет родителя, или его позу покоя относительно родителя.

<a id="entry-0a29ae02eb5deb"></a>

### `set_autocalculate_length_and_angle(auto_calculate: bool) → void`

[skeleton_2d.cpp, строка 455](../source/scene/a5ab0c9351c2be.html#f15)

Если установлено значение `true`, узел [Bone2D](type-Bone2D.md) попытается автоматически рассчитать угол и длину кости, используя первый дочерний узел [Bone2D](type-Bone2D.md), если таковой существует. Если таковых нет, [Bone2D](type-Bone2D.md) не сможет автоматически рассчитать эти значения и выведет предупреждение.

<a id="entry-c8614a396bb600"></a>

### `set_bone_angle(angle: float) → void`

[skeleton_2d.cpp, строка 479](../source/scene/a5ab0c9351c2be.html#f19)

Устанавливает угол кости для [Bone2D](type-Bone2D.md). Обычно устанавливается на поворот от [Bone2D](type-Bone2D.md) к дочернему узлу [Bone2D](type-Bone2D.md).
**Примечание:** Это отличается от поворота [Bone2D](type-Bone2D.md). Угол кости — это поворот кости, показанный гизмо (gizmo), на который не влияет `Node2D.transform` [Bone2D](type-Bone2D.md).

<a id="entry-4ecccb69f2b491"></a>

### `set_length(length: float) → void`

[skeleton_2d.cpp, строка 467](../source/scene/a5ab0c9351c2be.html#f17)

Устанавливает длину кости в [Bone2D](type-Bone2D.md).

## Свойства

<a id="entry-cd416c88e760b3"></a>

### `rest`

Тип `Transform2D` · Запись `set_rest` · Чтение `get_rest` · По умолчанию `Transform2D(0, 0, 0, 0, 0, 0)`

Остаточное преобразование кости. Вы можете сбросить преобразования узла на это значение, используя `apply_rest`.

## Дополнительные методы в дампе Windows

<a id="entry-d29ba19a1ea0bb"></a>

### `set_rest(rest: Transform2D) → void`

[skeleton_2d.cpp, строка 387](../source/scene/a5ab0c9351c2be.html#f8)

Записывает значение свойства `rest`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc919ac80a6b73"></a>

### `get_rest() → Transform2D`

[skeleton_2d.cpp, строка 396](../source/scene/a5ab0c9351c2be.html#f9)

Возвращает значение свойства `rest`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/skeleton_2d.cpp](../source/scene/a5ab0c9351c2be.html)
