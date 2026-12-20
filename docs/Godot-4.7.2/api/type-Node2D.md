# Node2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Node2D.xml)

Игровой 2D-объект, наследуемый всеми 2D-узлами. Имеет позицию, поворот, масштаб и наклон.

Игровой 2D-объект с преобразованием (положение, поворот и масштаб). Все 2D-узлы, включая физические объекты и спрайты, наследуются от Node2D. Используйте Node2D в качестве родительского узла для перемещения, масштабирования и поворота дочерних элементов в 2D-проекте. Также дает контроль над порядком рендеринга узла.
**Примечание:** Поскольку и [Node2D](type-Node2D.md), и [Control](type-Control.md) наследуются от [CanvasItem](type-CanvasItem.md), они разделяют несколько концепций из класса, таких как свойства `CanvasItem.z_index` и `CanvasItem.visible`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Custom drawing in 2D](../manual/tutorials/2d/custom_drawing_in_2d.html)
- [All 2D Demos](https://github.com/godotengine/godot-demo-projects/tree/master/2d)

## Методы

<a id="entry-46b96749826ca8"></a>

### `apply_scale(ratio: Vector2) → void`

[node_2d.cpp, строка 268](../source/scene/68112e0e6f70d1.html#f28)

Умножает текущий масштаб на вектор `ratio`.

<a id="entry-f1c2d46b2c5ca4"></a>

### `get_angle_to(point: Vector2) → float`

[node_2d.cpp, строка 420](../source/scene/68112e0e6f70d1.html#f45)

Модификаторы `const` · keywords `look_at`

Возвращает угол между узлом и точкой `point` в радианах. См. также `look_at`.
[Иллюстрация возвращаемого угла.](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/node2d_get_angle_to.png)

<a id="entry-9609a7931e525c"></a>

### `get_relative_transform_to_parent(parent: Node) → Transform2D`

[node_2d.cpp, строка 398](../source/scene/68112e0e6f70d1.html#f43)

Модификаторы `const`

Возвращает [Transform2D](type-Transform2D.md) относительно родителя данного узла.

<a id="entry-8832d7b854c425"></a>

### `global_translate(offset: Vector2) → void`

[node_2d.cpp, строка 263](../source/scene/68112e0e6f70d1.html#f27)

Добавляет вектор `offset` к глобальной позиции узла.

<a id="entry-7d1b5244f20d88"></a>

### `look_at(point: Vector2) → void`

[node_2d.cpp, строка 415](../source/scene/68112e0e6f70d1.html#f44)

Поворачивает узел так, чтобы его локальная ось +X указывала на `point`, которая, как ожидается, будет использовать глобальные координаты. Этот метод представляет собой комбинацию методов `rotate` и `get_angle_to`.
`point` не должен совпадать с положением узла, иначе узел всегда будет смотреть вправо.

<a id="entry-6e0a4873e076fe"></a>

### `move_local_x(delta: float, scaled: bool = false) → void`

keywords `translate_object_local`

Применяет локальное смещение по оси X узла на основе `delta`. Если `scaled` равен `false`, нормализует движение так, чтобы оно не зависело от `scale` узла.

<a id="entry-5b7ebe71825fab"></a>

### `move_local_y(delta: float, scaled: bool = false) → void`

keywords `translate_object_local`

Применяет локальное смещение по оси Y узла на основе `delta`. Если `scaled` равен `false`, нормализует движение так, чтобы оно не зависело от `scale` узла.

<a id="entry-f3bc88726b046b"></a>

### `rotate(radians: float) → void`

[node_2d.cpp, строка 253](../source/scene/68112e0e6f70d1.html#f25)

Применяет вращение к узлу в радианах, начиная с его текущего положения. Это эквивалентно `rotation += radians`.

<a id="entry-5a117e6c0d73c9"></a>

### `to_global(local_point: Vector2) → Vector2`

[node_2d.cpp, строка 430](../source/scene/68112e0e6f70d1.html#f47)

Модификаторы `const`

Преобразует предоставленную локальную позицию в позицию в глобальном координатном пространстве. Ожидается, что входные данные будут локальными относительно [Node2D](type-Node2D.md), на котором они вызваны. Например, применение этого метода к позициям дочерних узлов правильно преобразует их позиции в глобальное координатное пространство, но применение его к собственной позиции узла даст неверный результат, поскольку он включит собственную трансформацию узла в его глобальную позицию.

<a id="entry-9da5c31c4df123"></a>

### `to_local(global_point: Vector2) → Vector2`

[node_2d.cpp, строка 425](../source/scene/68112e0e6f70d1.html#f46)

Модификаторы `const`

Преобразует предоставленную глобальную позицию в позицию в локальном координатном пространстве. Выход будет локальным относительно [Node2D](type-Node2D.md), на котором он вызван. Например, он подходит для определения позиций дочерних узлов, но не подходит для определения своей собственной позиции относительно своего родителя.

<a id="entry-d7077ccc9c6d09"></a>

### `translate(offset: Vector2) → void`

[node_2d.cpp, строка 258](../source/scene/68112e0e6f70d1.html#f26)

Перемещает узел на заданное значение `offset` в локальных координатах. Это эквивалентно `position += offset`.

## Свойства

<a id="entry-dd53d1f661f164"></a>

### `global_position`

Тип `Vector2` · Запись `set_global_position` · Чтение `get_global_position`

Начальное положение окна определяется `position`.

<a id="entry-d1bcf66d798ae0"></a>

### `global_rotation`

Тип `float` · Запись `set_global_rotation` · Чтение `get_global_rotation`

Глобальное вращение в радианах. См. также `rotation`.

<a id="entry-6a8a415c98e0c5"></a>

### `global_rotation_degrees`

Тип `float` · Запись `set_global_rotation_degrees` · Чтение `get_global_rotation_degrees`

Вспомогательное свойство для доступа к `global_rotation` в градусах вместо радиан. См. также `rotation_degrees`.

<a id="entry-eba629c8cf3918"></a>

### `global_scale`

Тип `Vector2` · Запись `set_global_scale` · Чтение `get_global_scale`

Глобальный масштаб. См. также `scale`.

<a id="entry-3c49c9bdd45ea7"></a>

### `global_skew`

Тип `float` · Запись `set_global_skew` · Чтение `get_global_skew`

Глобальный перекос в радианах. См. также `skew`.

<a id="entry-33ab3d6d9c60ad"></a>

### `global_transform`

Тип `Transform2D` · Запись `set_global_transform` · Чтение `get_global_transform`

Глобальный [Transform2D](type-Transform2D.md). См. также `transform`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

Позиция относительно родителя узла. См. также `global_position`.

<a id="entry-60156d91126a74"></a>

### `rotation`

Тип `float` · Запись `set_rotation` · Чтение `get_rotation` · По умолчанию `0.0`

Вращение в радианах относительно родителя узла. См. также `global_rotation`.
**Примечание:** Это свойство редактируется в инспекторе в градусах. Если вы хотите использовать градусы в скрипте, используйте `rotation_degrees`.

<a id="entry-bd666dbb6d0112"></a>

### `rotation_degrees`

Тип `float` · Запись `set_rotation_degrees` · Чтение `get_rotation_degrees`

Вспомогательное свойство для доступа к `rotation` в градусах вместо радиан. См. также `global_rotation_degrees`.

<a id="entry-7d84d7ce9fb83a"></a>

### `scale`

Тип `Vector2` · Запись `set_scale` · Чтение `get_scale` · По умолчанию `Vector2(1, 1)`

Масштаб узла относительно родительского узла. Немасштабированное значение: `(1, 1)`. См. также `global_scale`.
**Примечание:** Отрицательные масштабы X в 2D не разлагаются из матрицы преобразования. Из-за способа представления масштаба с помощью матриц преобразования в Godot отрицательные масштабы на оси X будут изменены на отрицательные масштабы на оси Y и поворот на 180 градусов при разложении.

<a id="entry-85c8777a554658"></a>

### `skew`

Тип `float` · Запись `set_skew` · Чтение `get_skew` · По умолчанию `0.0`

Если установлено ненулевое значение, наклоняет узел в одном или другом направлении. Это можно использовать для псевдо-3D эффектов. См. также `global_skew`.
**Примечание:** Наклон выполняется только по оси X и *между* вращением и масштабированием.
**Примечание:** Это свойство редактируется в инспекторе в градусах. Если вы хотите использовать градусы в скрипте, используйте `skew = deg_to_rad(value_in_degrees)`.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform2D` · Запись `set_transform` · Чтение `get_transform`

[Transform2D](type-Transform2D.md) узла относительно родителя узла. См. также `global_transform`.

## Дополнительные методы в дампе Windows

<a id="entry-abced804fe6b76"></a>

### `set_position(position: Vector2) → void`

[node_2d.cpp, строка 159](../source/scene/68112e0e6f70d1.html#f14)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ecfc9913521f7f"></a>

### `set_rotation(radians: float) → void`

[node_2d.cpp, строка 168](../source/scene/68112e0e6f70d1.html#f15)

Записывает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8a54c62bf0400c"></a>

### `set_rotation_degrees(degrees: float) → void`

[node_2d.cpp, строка 177](../source/scene/68112e0e6f70d1.html#f16)

Записывает значение свойства `rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6929315a0f7890"></a>

### `set_skew(radians: float) → void`

[node_2d.cpp, строка 182](../source/scene/68112e0e6f70d1.html#f17)

Записывает значение свойства `skew`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ec71d75ee6449"></a>

### `set_scale(scale: Vector2) → void`

[node_2d.cpp, строка 191](../source/scene/68112e0e6f70d1.html#f18)

Записывает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[node_2d.cpp, строка 207](../source/scene/68112e0e6f70d1.html#f19)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3258c766a7352"></a>

### `get_rotation() → float`

[node_2d.cpp, строка 216](../source/scene/68112e0e6f70d1.html#f20)

Возвращает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c851e5b0ec4425"></a>

### `get_rotation_degrees() → float`

[node_2d.cpp, строка 225](../source/scene/68112e0e6f70d1.html#f21)

Возвращает значение свойства `rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66842b3c2342db"></a>

### `get_skew() → float`

[node_2d.cpp, строка 230](../source/scene/68112e0e6f70d1.html#f22)

Возвращает значение свойства `skew`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9bbbf68155d2e"></a>

### `get_scale() → Vector2`

[node_2d.cpp, строка 239](../source/scene/68112e0e6f70d1.html#f23)

Возвращает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-572af131e11c09"></a>

### `set_global_position(position: Vector2) → void`

[node_2d.cpp, строка 298](../source/scene/68112e0e6f70d1.html#f32)

Записывает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ec726cf6f1e1a"></a>

### `get_global_position() → Vector2`

[node_2d.cpp, строка 293](../source/scene/68112e0e6f70d1.html#f31)

Возвращает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-896f51b0d18557"></a>

### `set_global_rotation(radians: float) → void`

[node_2d.cpp, строка 324](../source/scene/68112e0e6f70d1.html#f36)

Записывает значение свойства `global_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5d745fcf31ff4a"></a>

### `set_global_rotation_degrees(degrees: float) → void`

[node_2d.cpp, строка 338](../source/scene/68112e0e6f70d1.html#f37)

Записывает значение свойства `global_rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b35826093376a2"></a>

### `get_global_rotation() → float`

[node_2d.cpp, строка 309](../source/scene/68112e0e6f70d1.html#f33)

Возвращает значение свойства `global_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c18cc9012c51bf"></a>

### `get_global_rotation_degrees() → float`

[node_2d.cpp, строка 314](../source/scene/68112e0e6f70d1.html#f34)

Возвращает значение свойства `global_rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6409684c4cbb56"></a>

### `set_global_skew(radians: float) → void`

[node_2d.cpp, строка 343](../source/scene/68112e0e6f70d1.html#f38)

Записывает значение свойства `global_skew`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f14de8e15d4c7f"></a>

### `get_global_skew() → float`

[node_2d.cpp, строка 319](../source/scene/68112e0e6f70d1.html#f35)

Возвращает значение свойства `global_skew`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-421fa95b2b5218"></a>

### `set_global_scale(scale: Vector2) → void`

[node_2d.cpp, строка 362](../source/scene/68112e0e6f70d1.html#f40)

Записывает значение свойства `global_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abc56cab6f16cb"></a>

### `get_global_scale() → Vector2`

[node_2d.cpp, строка 357](../source/scene/68112e0e6f70d1.html#f39)

Возвращает значение свойства `global_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-60aadffa87a82b"></a>

### `set_transform(xform: Transform2D) → void`

[node_2d.cpp, строка 376](../source/scene/68112e0e6f70d1.html#f41)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-86d43724f7919c"></a>

### `set_global_transform(xform: Transform2D) → void`

[node_2d.cpp, строка 388](../source/scene/68112e0e6f70d1.html#f42)

Записывает значение свойства `global_transform`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/2d/node_2d.cpp](../source/scene/68112e0e6f70d1.html)
- [scene/2d/node_2d.h](../source/scene/76153d27e289be.html)
