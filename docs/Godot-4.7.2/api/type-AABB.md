# AABB

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AABB.xml)

Ограничивающая рамка, выровненная по трехмерным осям.

Встроенный тип [Variant](type-Variant.md) [AABB](type-AABB.md) представляет собой ограничивающий прямоугольник, выровненный по осям, в трёхмерном пространстве. Он определяется параметрами `position` и `size`, которые равны [Vector3](type-Vector3.md). Он часто используется для быстрых тестов на перекрытие (см. `intersects`). Хотя сам [AABB](type-AABB.md) выровнен по осям, его можно комбинировать с [Transform3D](type-Transform3D.md) для представления повёрнутого или наклонённого ограничивающего прямоугольника.
Он использует координаты с плавающей точкой. 2D аналогом [AABB](type-AABB.md) является [Rect2](type-Rect2.md). Версии [AABB](type-AABB.md) с целочисленными координатами не существует.
**Примечание:** Отрицательные значения `size` не поддерживаются. При отрицательном размере большинство методов [AABB](type-AABB.md) работают некорректно. Используйте `abs` для получения эквивалентного [AABB](type-AABB.md) с неотрицательным размером.
**Примечание:** В булевом контексте [AABB](type-AABB.md) вычисляется как `false`, если и `position`, и `size` равны нулю (равны `Vector3.ZERO`). В противном случае он всегда вычисляется как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)
- [Advanced vector math](../manual/tutorials/math/vectors_advanced.html)

## Методы

<a id="entry-4c36e6c2a20eb6"></a>

### `abs() → AABB`

[aabb.h, строка 113](../source/core/1b5730c29d4d0d.html#f11)

Модификаторы `const`

Возвращает эквивалент [AABB](type-AABB.md) для данного ограничивающего прямоугольника, ширина, высота и глубина которого изменены так, чтобы они были неотрицательными значениями.



```gdscript
var box = AABB(Vector3(5, 0, 5), Vector3(-20, -10, -5))
var absolute = box.abs()
print(absolute.position) # Выводит (-15.0, -10.0, 0.0)
print(absolute.size)     # Выводит (20.0, 10.0, 5.0)
```




```csharp
var box = new Aabb(new Vector3(5, 0, 5), new Vector3(-20, -10, -5));
var absolute = box.Abs();
GD.Print(absolute.Position); // Выводит (-15, -10, 0)
GD.Print(absolute.Size);     // Выводит (20, 10, 5)
```



**Примечание:** Рекомендуется использовать этот метод, когда `size` отрицательный, так как большинство других методов в Godot предполагают, что компоненты `size` больше, чем `0`.

<a id="entry-eb34d2e1ad6813"></a>

### `encloses(with: AABB) → bool`

[aabb.h, строка 210](../source/core/1b5730c29d4d0d.html#f20)

Модификаторы `const`

Возвращает `true`, если этот ограничивающий прямоугольник *полностью* охватывает прямоугольник `with`. Края обоих прямоугольников включены.



```gdscript
var a = AABB(Vector3(0, 0, 0), Vector3(4, 4, 4))
var b = AABB(Vector3(1, 1, 1), Vector3(3, 3, 3))
var c = AABB(Vector3(2, 2, 2), Vector3(8, 8, 8))

print(a.encloses(a)) # Выводит true
print(a.encloses(b)) # Выводит true
print(a.encloses(c)) # Выводит false
```




```csharp
var a = new Aabb(new Vector3(0, 0, 0), new Vector3(4, 4, 4));
var b = new Aabb(new Vector3(1, 1, 1), new Vector3(3, 3, 3));
var c = new Aabb(new Vector3(2, 2, 2), new Vector3(8, 8, 8));

GD.Print(a.Encloses(a)); // Выводит True
GD.Print(a.Encloses(b)); // Выводит True
GD.Print(a.Encloses(c)); // Выводит False
```

<a id="entry-b616fa0ddf12c9"></a>

### `expand(to_point: Vector3) → AABB`

[aabb.cpp, строка 345](../source/core/0cc84a5c9024b0.html#f14)

Модификаторы `const`

Возвращает копию этого ограничивающего прямоугольника, расширенного для выравнивания краев с заданным `to_point`, если это необходимо.



```gdscript
var box = AABB(Vector3(0, 0, 0), Vector3(5, 2, 5))

box = box.expand(Vector3(10, 0, 0))
print(box.position) # Выводит (0.0, 0.0, 0.0)
print(box.size)     # Выводит (10.0, 2.0, 5.0)

box = box.expand(Vector3(-5, 0, 5))
print(box.position) # Выводит (-5.0, 0.0, 0.0)
print(box.size)     # Выводит (15.0, 2.0, 5.0)
```




```csharp
var box = new Aabb(new Vector3(0, 0, 0), new Vector3(5, 2, 5));

box = box.Expand(new Vector3(10, 0, 0));
GD.Print(box.Position); // Выводит (0, 0, 0)
GD.Print(box.Size);     // Выводит (10, 2, 5)

box = box.Expand(new Vector3(-5, 0, 5));
GD.Print(box.Position); // Выводит  (-5, 0, 0)
GD.Print(box.Size);     // Выводит (15, 2, 5)
```

<a id="entry-ef05129354112d"></a>

### `get_center() → Vector3`

[aabb.h, строка 131](../source/core/1b5730c29d4d0d.html#f14)

Модификаторы `const`

Возвращает центральную точку ограничивающего прямоугольника. Это то же самое, что и `position + (size / 2.0)`.

<a id="entry-077af9dccf1a40"></a>

### `get_endpoint(idx: int) → Vector3`

[aabb.h, строка 244](../source/core/1b5730c29d4d0d.html#f22)

Модификаторы `const`

Возвращает положение одной из 8 вершин, составляющих этот ограничивающий параллелепипед. Если `idx` равен `0`, это то же самое, что и `position`, а если `idx` равен `7`, это то же самое, что и `end`.

<a id="entry-6b5a677ab76ae0"></a>

### `get_longest_axis() → Vector3`

[aabb.cpp, строка 275](../source/core/0cc84a5c9024b0.html#f9)

Модификаторы `const`

Возвращает самую длинную нормализованную ось `size` этого ограничивающего прямоугольника в виде [Vector3](type-Vector3.md) (`Vector3.RIGHT`, `Vector3.UP` или `Vector3.BACK`).



```gdscript
var box = AABB(Vector3(0, 0, 0), Vector3(2, 4, 8))

print(box.get_longest_axis())       # Выводит (0.0, 0.0, 1.0)
print(box.get_longest_axis_index()) # Выводит 2
print(box.get_longest_axis_size())  # Выводит 8.0
```




```csharp
var box = new Aabb(new Vector3(0, 0, 0), new Vector3(2, 4, 8));

GD.Print(box.GetLongestAxis());      // Выводит (0, 0, 1)
GD.Print(box.GetLongestAxisIndex()); // Выводит Z
GD.Print(box.GetLongestAxisSize());  // Выводит 8
```



См. также `get_longest_axis_index` и `get_longest_axis_size`.

<a id="entry-e0f7e55b545b29"></a>

### `get_longest_axis_index() → int`

[aabb.cpp, строка 291](../source/core/0cc84a5c9024b0.html#f10)

Модификаторы `const`

Возвращает индекс самой длинной оси `size` этого ограничивающего прямоугольника (см. `Vector3.AXIS_X`, `Vector3.AXIS_Y` и `Vector3.AXIS_Z`).
Пример см. в `get_longest_axis`.

<a id="entry-01b332b2b19699"></a>

### `get_longest_axis_size() → float`

[aabb.h, строка 399](../source/core/1b5730c29d4d0d.html#f28)

Модификаторы `const`

Возвращает самое длинное измерение `size` этого ограничивающего прямоугольника.
Пример см. в `get_longest_axis`.

<a id="entry-0efc555f74edc2"></a>

### `get_shortest_axis() → Vector3`

[aabb.cpp, строка 307](../source/core/0cc84a5c9024b0.html#f11)

Модификаторы `const`

Возвращает самую короткую нормализованную ось `size` этого ограничивающего прямоугольника в виде [Vector3](type-Vector3.md) (`Vector3.RIGHT`, `Vector3.UP` или `Vector3.BACK`).



```gdscript
var box = AABB(Vector3(0, 0, 0), Vector3(2, 4, 8))

print(box.get_shortest_axis())       # Выводит (1.0, 0.0, 0.0)
print(box.get_shortest_axis_index()) # Выводит 0
print(box.get_shortest_axis_size())  # Выводит 2.0
```




```csharp
var box = new Aabb(new Vector3(0, 0, 0), new Vector3(2, 4, 8));

GD.Print(box.GetShortestAxis());      // Выводит (1, 0, 0)
GD.Print(box.GetShortestAxisIndex()); // Выводит X
GD.Print(box.GetShortestAxisSize());  // Выводит 2
```



См. также `get_shortest_axis_index` и `get_shortest_axis_size`.

<a id="entry-a9be5520ce1987"></a>

### `get_shortest_axis_index() → int`

[aabb.cpp, строка 323](../source/core/0cc84a5c9024b0.html#f12)

Модификаторы `const`

Возвращает индекс самой короткой оси `size` этого ограничивающего прямоугольника (см. `Vector3.AXIS_X`, `Vector3.AXIS_Y` и `Vector3.AXIS_Z`).
Пример см. в `get_shortest_axis`.

<a id="entry-0f6febfd188d6a"></a>

### `get_shortest_axis_size() → float`

[aabb.h, строка 413](../source/core/1b5730c29d4d0d.html#f29)

Модификаторы `const`

Возвращает наименьшее измерение `size` этого ограничивающего прямоугольника.
Пример см. в `get_shortest_axis`.

<a id="entry-c5d30bbee2b0e0"></a>

### `get_support(direction: Vector3) → Vector3`

[aabb.h, строка 230](../source/core/1b5730c29d4d0d.html#f21)

Модификаторы `const`

Возвращает позицию вершины этого ограничивающего прямоугольника, которая находится дальше всего в заданном направлении. Эта точка обычно известна как опорная точка в алгоритмах обнаружения столкновений.

<a id="entry-2f72eb4a6ca45a"></a>

### `get_volume() → float`

[aabb.cpp, строка 36](../source/core/0cc84a5c9024b0.html#f0)

Модификаторы `const`

Возвращает объем ограничивающего прямоугольника. Это эквивалентно `size.x * size.y * size.z`. См. также `has_volume`.

<a id="entry-e834f091c1231a"></a>

### `grow(by: float) → AABB`

[aabb.cpp, строка 351](../source/core/0cc84a5c9024b0.html#f15)

Модификаторы `const`

Возвращает копию этого ограничивающего прямоугольника, расширенного со всех сторон на указанное значение `by`. Отрицательное значение вместо этого сжимает прямоугольник.



```gdscript
var a = AABB(Vector3(4, 4, 4), Vector3(8, 8, 8)).grow(4)
print(a.position) # Выводит (0.0, 0.0, 0.0)
print(a.size)     # Выводит (16.0, 16.0, 16.0)

var b = AABB(Vector3(0, 0, 0), Vector3(8, 4, 2)).grow(2)
print(b.position) # Выводит (-2.0, -2.0, -2.0)
print(b.size)     # Выводит (12.0, 8.0, 6.0)
```




```csharp
var a = new Aabb(new Vector3(4, 4, 4), new Vector3(8, 8, 8)).Grow(4);
GD.Print(a.Position); // Выводит (0, 0, 0)
GD.Print(a.Size);     // Выводит (16, 16, 16)

var b = new Aabb(new Vector3(0, 0, 0), new Vector3(8, 4, 2)).Grow(2);
GD.Print(b.Position); // Выводит (-2, -2, -2)
GD.Print(b.Size);     // Выводит (12, 8, 6)
```

<a id="entry-7fdc7782aff195"></a>

### `has_point(point: Vector3) → bool`

[aabb.h, строка 328](../source/core/1b5730c29d4d0d.html#f25)

Модификаторы `const`

Возвращает `true`, если ограничивающий прямоугольник содержит заданный `point`. По соглашению, точки точно на правой, верхней и передней сторонах **не** включены.
**Примечание:** Этот метод ненадежен для [AABB](type-AABB.md) с *отрицательным* `size`. Сначала используйте `abs`, чтобы получить допустимый ограничивающий прямоугольник.

<a id="entry-9f38ae43f41998"></a>

### `has_surface() → bool`

[aabb.h, строка 53](../source/core/1b5730c29d4d0d.html#f1)

Модификаторы `const`

Возвращает `true`, если этот ограничивающий прямоугольник имеет поверхность или длину, то есть хотя бы один компонент `size` больше, чем `0`. В противном случае возвращает `false`.

<a id="entry-5cfafa640403f3"></a>

### `has_volume() → bool`

[aabb.h, строка 49](../source/core/1b5730c29d4d0d.html#f0)

Модификаторы `const`

Возвращает `true`, если ширина, высота и глубина этого ограничивающего прямоугольника положительны. См. также `get_volume`.

<a id="entry-1c878bb64995f1"></a>

### `intersection(with: AABB) → AABB`

[aabb.cpp, строка 79](../source/core/0cc84a5c9024b0.html#f5)

Модификаторы `const`

Возвращает пересечение между этим ограничивающим прямоугольником и `with`. Если прямоугольники не пересекаются, возвращает пустой [AABB](type-AABB.md). Если прямоугольники пересекаются по краю, возвращает плоский [AABB](type-AABB.md) без объема (см. `has_surface` и `has_volume`).



```gdscript
var box1 = AABB(Vector3(0, 0, 0), Vector3(5, 2, 8))
var box2 = AABB(Vector3(2, 0, 2), Vector3(8, 4, 4))

var intersection = box1.intersection(box2)
print(intersection.position) # Выводит (2.0, 0.0, 2.0)
print(intersection.size)     # Выводит (3.0, 2.0, 4.0)
```




```csharp
var box1 = new Aabb(new Vector3(0, 0, 0), new Vector3(5, 2, 8));
var box2 = new Aabb(new Vector3(2, 0, 2), new Vector3(8, 4, 4));

var intersection = box1.Intersection(box2);
GD.Print(intersection.Position); // Выводит (2, 0, 2)
GD.Print(intersection.Size);     // Выводит (3, 2, 4)
```



**Примечание:** Если вам нужно только узнать, пересекаются ли два ограничивающих прямоугольника, используйте вместо этого `intersects`.

<a id="entry-f9bc0019356860"></a>

### `intersects(with: AABB) → bool`

[aabb.h, строка 154](../source/core/1b5730c29d4d0d.html#f18)

Модификаторы `const`

Возвращает `true`, если этот ограничивающий прямоугольник перекрывается с прямоугольником `with`. Края обоих прямоугольников *всегда* исключаются.

<a id="entry-d639e0e7998632"></a>

### `intersects_plane(plane: Plane) → bool`

[aabb.cpp, строка 249](../source/core/0cc84a5c9024b0.html#f8)

Модификаторы `const`

Возвращает `true`, если этот ограничивающий прямоугольник находится по обе стороны заданной `plane`.

<a id="entry-1e94b2c857ccf5"></a>

### `intersects_ray(from: Vector3, dir: Vector3) → Variant`

[aabb.h, строка 82](../source/core/1b5730c29d4d0d.html#f10)

Модификаторы `const`

Возвращает первую точку пересечения этого ограничивающего прямоугольника и заданного луча в виде [Vector3](type-Vector3.md). Если пересечения не происходит, возвращает `null`.
Луч начинается в `from`, смотрит в `dir` и простирается в бесконечность.

<a id="entry-18aee9e4ee8664"></a>

### `intersects_segment(from: Vector3, to: Vector3) → Variant`

[aabb.cpp, строка 184](../source/core/0cc84a5c9024b0.html#f7)

Модификаторы `const`

Возвращает первую точку пересечения этого ограничивающего прямоугольника и заданного сегмента в виде [Vector3](type-Vector3.md). Если пересечения не происходит, возвращает `null`.
Сегмент начинается в `from` и заканчивается в `to`.

<a id="entry-2aba5599f44b57"></a>

### `is_equal_approx(aabb: AABB) → bool`

[aabb.cpp, строка 67](../source/core/0cc84a5c9024b0.html#f2)

Модификаторы `const`

Возвращает `true`, если этот ограничивающий прямоугольник и `aabb` приблизительно равны, вызывая `Vector3.is_equal_approx` для `position` и `size`.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[aabb.cpp, строка 75](../source/core/0cc84a5c9024b0.html#f4)

Модификаторы `const`

Возвращает `true`, если значения этого ограничивающего прямоугольника конечны, вызывая `Vector3.is_finite` для `position` и `size`.

<a id="entry-83c5005cde8de1"></a>

### `merge(with: AABB) → AABB`

[aabb.cpp, строка 339](../source/core/0cc84a5c9024b0.html#f13)

Модификаторы `const`

Возвращает [AABB](type-AABB.md), который охватывает как этот ограничивающий прямоугольник, так и `with` по краям. См. также `encloses`.

## Конструкторы

<a id="entry-a51fe88899712f"></a>

### `AABB() → AABB`

[aabb.h, строка 148](../source/core/1b5730c29d4d0d.html#f17)

Создает [AABB](type-AABB.md) с его `position` и `size`, установленными на `Vector3.ZERO`.

<a id="entry-a3d93213930fc0"></a>

### `AABB(from: AABB) → AABB`

[aabb.h, строка 148](../source/core/1b5730c29d4d0d.html#f17)

Создает [AABB](type-AABB.md) как копию заданного [AABB](type-AABB.md).

<a id="entry-d50e52b266172d"></a>

### `AABB(position: Vector3, size: Vector3) → AABB`

[aabb.h, строка 148](../source/core/1b5730c29d4d0d.html#f17)

Создает [AABB](type-AABB.md) по `position` и `size`.

## Операторы

<a id="entry-e0c23fbe7e40fa"></a>

### `operator !=(right: AABB) → bool`

Возвращает `true`, если `position` или `size` обоих ограничивающих рамок не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

<a id="entry-8139bff9b3b1e2"></a>

### `operator *(right: Transform3D) → AABB`

Обратно преобразует (умножает) [AABB](type-AABB.md) на заданную матрицу преобразования [Transform3D](type-Transform3D.md), при условии, что базис преобразования ортонормален (т. е. поворот/отражение хороши, масштабирование/перекос — нет).
`aabb * transform` эквивалентно `transform.inverse() * aabb`. См. `Transform3D.inverse`.
Для преобразования с помощью обратного аффинного преобразования (например, с масштабированием) вместо этого можно использовать `transform.affine_inverse() * aabb`. См. `Transform3D.affine_inverse`.

<a id="entry-b1cfda877c059f"></a>

### `operator ==(right: AABB) → bool`

Возвращает `true`, если и `position` и `size` ограничивающих рамок в точности равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

## Свойства

<a id="entry-824e7b7789063a"></a>

### `end`

Тип `Vector3` · По умолчанию `Vector3(0, 0, 0)`

Конечная точка. Обычно это угол сверху справа и сзади ограничивающего прямоугольника, и эквивалентно `position + size`. Установка этой точки влияет на `size`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector3` · По умолчанию `Vector3(0, 0, 0)`

Начальная точка. Обычно это нижний левый угол спереди ограничивающей рамки.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · По умолчанию `Vector3(0, 0, 0)`

Ширина, высота и глубина ограничивающего прямоугольника, начиная с `position`. Установка этого значения также влияет на точку `end`.
**Примечание:** Рекомендуется устанавливать ширину, высоту и глубину на неотрицательные значения. Это связано с тем, что большинство методов в Godot предполагают, что `position` — это нижний левый передний угол, а `end` — это верхний правый задний угол. Чтобы получить эквивалентный ограничивающий прямоугольник с неотрицательным размером, используйте `abs`.

## Реализация в исходниках

- [core/math/aabb.cpp](../source/core/0cc84a5c9024b0.html)
- [core/math/aabb.h](../source/core/1b5730c29d4d0d.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `AABB == Variant → bool`
- `AABB != Variant → bool`
- `AABB not  → bool`
- `AABB == AABB → bool`
- `AABB != AABB → bool`
- `AABB * Transform3D → AABB`
- `AABB in Dictionary → bool`
- `AABB in Array → bool`
- Конструктор ABI №0 · `AABB()`
- Конструктор ABI №1 · `AABB(from: AABB)`
- Конструктор ABI №2 · `AABB(position: Vector3, size: Vector3)`
