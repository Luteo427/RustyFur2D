# Geometry2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Geometry2D.xml)

Предоставляет методы для некоторых распространенных двумерных геометрических операций.

Предоставляет набор вспомогательных функций для создания геометрических фигур, вычисления пересечений между фигурами и обработки различных других геометрических операций в 2D.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-10169ba69b806a"></a>

### `bresenham_line(from: Vector2i, to: Vector2i) → Vector2i[]`

[core_bind.cpp, строка 1101](../source/core/4d5744a7510ae3.html#f138) · [geometry_2d.h, строка 464](../source/core/c9efd28401ac18.html#f29)

Возвращает [линию Брезенхэма](https://en.wikipedia.org/wiki/Bresenham%27s_line_algorithm) между точками `from` и `to`. Линия Брезенхэма — это ряд пикселей, которые рисуют линию и всегда имеют толщину 1 пиксель в каждой строке и столбце чертежа (ни больше, ни меньше).
Пример кода для рисования линии между двумя узлами [Marker2D](type-Marker2D.md) с использованием ряда вызовов `CanvasItem.draw_rect`:


```
func _draw():
	for pixel in Geometry2D.bresenham_line($MarkerA.position, $MarkerB.position):
		draw_rect(Rect2(pixel, Vector2.ONE), Color.WHITE)
```

<a id="entry-921ae0ce1dddb8"></a>

### `clip_polygons(polygon_a: PackedVector2Array, polygon_b: PackedVector2Array) → PackedVector2Array[]`

[core_bind.cpp, строка 1000](../source/core/4d5744a7510ae3.html#f130) · [geometry_2d.h, строка 311](../source/core/c9efd28401ac18.html#f15)

Обрезает `polygon_a` по `polygon_b` и возвращает массив обрезанных полигонов. Это выполняет `OPERATION_DIFFERENCE` между полигонами. Возвращает пустой массив, если `polygon_b` полностью перекрывает `polygon_a`.
Если `polygon_b` заключен в `polygon_a`, возвращает внешний полигон (границу) и внутренний полигон (отверстие), которые можно различить, вызвав `is_polygon_clockwise`.

<a id="entry-38cad6ebd718f2"></a>

### `clip_polyline_with_polygon(polyline: PackedVector2Array, polygon: PackedVector2Array) → PackedVector2Array[]`

[core_bind.cpp, строка 1033](../source/core/4d5744a7510ae3.html#f133) · [geometry_2d.h, строка 323](../source/core/c9efd28401ac18.html#f18)

Обрезает `polyline` по `polygon` и возвращает массив обрезанных полилиний. Это выполняет `OPERATION_DIFFERENCE` между полилинией и полигоном. Эту операцию можно рассматривать как разрезание линии с замкнутой формой.

<a id="entry-91e754c6fb46b9"></a>

### `convex_hull(points: PackedVector2Array) → PackedVector2Array`

[core_bind.cpp, строка 974](../source/core/4d5744a7510ae3.html#f127) · [geometry_2d.h, строка 436](../source/core/c9efd28401ac18.html#f28)

Учитывая массив [Vector2](type-Vector2.md), возвращает выпуклую оболочку как список точек в порядке против часовой стрелки. Последняя точка совпадает с первой.

<a id="entry-d637447dcc19b6"></a>

### `decompose_polygon_in_convex(polygon: PackedVector2Array) → PackedVector2Array[]`

[geometry_2d.cpp, строка 122](../source/core/35680e030156e7.html#f2) · [core_bind.cpp, строка 978](../source/core/4d5744a7510ae3.html#f128)

Разбивает `polygon` на несколько выпуклых оболочек и возвращает массив [PackedVector2Array](type-PackedVector2Array.md).

<a id="entry-3f6268437d0a0d"></a>

### `exclude_polygons(polygon_a: PackedVector2Array, polygon_b: PackedVector2Array) → PackedVector2Array[]`

[core_bind.cpp, строка 1022](../source/core/4d5744a7510ae3.html#f132) · [geometry_2d.h, строка 319](../source/core/c9efd28401ac18.html#f17)

Взаимно исключает общую область, определенную пересечением `polygon_a` и `polygon_b` (см. `intersect_polygons`), и возвращает массив исключенных полигонов. Это выполняет `OPERATION_XOR` между полигонами. Другими словами, возвращает все, кроме общей области между полигонами.
Операция может привести к получению внешнего полигона (границы) и внутреннего полигона (отверстия), которые можно различить, вызвав `is_polygon_clockwise`.

<a id="entry-2c72e6c993f3d3"></a>

### `get_closest_point_to_segment(point: Vector2, s1: Vector2, s2: Vector2) → Vector2`

[core_bind.cpp, строка 946](../source/core/4d5744a7510ae3.html#f120) · [geometry_2d.h, строка 103](../source/core/c9efd28401ac18.html#f1) · [geometry_2d.h, строка 108](../source/core/c9efd28401ac18.html#f2)

Возвращает 2D-точку на 2D-сегменте (`s1`, `s2`), которая находится ближе всего к `point`. Возвращаемая точка всегда будет находиться внутри указанного сегмента.

<a id="entry-f6b93362825d9b"></a>

### `get_closest_point_to_segment_uncapped(point: Vector2, s1: Vector2, s2: Vector2) → Vector2`

[core_bind.cpp, строка 950](../source/core/4d5744a7510ae3.html#f121) · [geometry_2d.h, строка 152](../source/core/c9efd28401ac18.html#f6) · [geometry_2d.h, строка 157](../source/core/c9efd28401ac18.html#f7)

Возвращает 2D-точку на 2D-линии, определенной (`s1`, `s2`), которая находится ближе всего к `point`. Возвращаемая точка может находиться внутри сегмента (`s1`, `s2`) или за его пределами, т. е. где-то на линии, выходящей из сегмента.

<a id="entry-1bc3275893bcb6"></a>

### `get_closest_points_between_segments(p1: Vector2, q1: Vector2, p2: Vector2, q2: Vector2) → PackedVector2Array`

[core_bind.cpp, строка 939](../source/core/4d5744a7510ae3.html#f119) · [geometry_2d.h, строка 44](../source/core/c9efd28401ac18.html#f0)

Учитывая два 2D-сегмента (`p1`, `q1`) и (`p2`, `q2`), находит те две точки на двух сегментах, которые находятся ближе всего друг к другу. Возвращает [PackedVector2Array](type-PackedVector2Array.md), который содержит эту точку на (`p1`, `q1`), а также сопутствующую точку на (`p2`, `q2`).

<a id="entry-21841285bdd62b"></a>

### `intersect_polygons(polygon_a: PackedVector2Array, polygon_b: PackedVector2Array) → PackedVector2Array[]`

[core_bind.cpp, строка 1011](../source/core/4d5744a7510ae3.html#f131) · [geometry_2d.h, строка 315](../source/core/c9efd28401ac18.html#f16)

Пересекает `polygon_a` с `polygon_b` и возвращает массив пересеченных полигонов. Это выполняет `OPERATION_INTERSECTION` между полигонами. Другими словами, возвращает общую область, разделяемую полигонами. Возвращает пустой массив, если пересечения не происходит.
Операция может привести к получению внешнего полигона (границы) и внутреннего полигона (отверстия), которые можно различить, вызвав `is_polygon_clockwise`.

<a id="entry-c13aa7b3f97055"></a>

### `intersect_polyline_with_polygon(polyline: PackedVector2Array, polygon: PackedVector2Array) → PackedVector2Array[]`

[core_bind.cpp, строка 1044](../source/core/4d5744a7510ae3.html#f134) · [geometry_2d.h, строка 327](../source/core/c9efd28401ac18.html#f19)

Пересекает `polyline` с `polygon` и возвращает массив пересеченных полилиний. Это выполняет `OPERATION_INTERSECTION` между полилинией и полигоном. Эту операцию можно рассматривать как нарезание линии замкнутой формой.

<a id="entry-a61c2ba502ac99"></a>

### `is_point_in_circle(point: Vector2, circle_position: Vector2, circle_radius: float) → bool`

[core_bind.cpp, строка 913](../source/core/4d5744a7510ae3.html#f115) · [geometry_2d.h, строка 227](../source/core/c9efd28401ac18.html#f11)

Возвращает `true`, если `point` находится внутри круга или если он расположен точно *на* границе круга, в противном случае возвращает `false`.

<a id="entry-1d62c43fa787c1"></a>

### `is_point_in_polygon(point: Vector2, polygon: PackedVector2Array) → bool`

[core_bind.cpp, строка 962](../source/core/4d5744a7510ae3.html#f124) · [geometry_2d.h, строка 382](../source/core/c9efd28401ac18.html#f25)

Возвращает `true`, если `point` находится внутри `polygon` или если она расположена точно *на* границе полигона, в противном случае возвращает `false`.

<a id="entry-bd35627e7424a5"></a>

### `is_polygon_clockwise(polygon: PackedVector2Array) → bool`

[core_bind.cpp, строка 958](../source/core/4d5744a7510ae3.html#f123) · [geometry_2d.h, строка 365](../source/core/c9efd28401ac18.html#f24)

Возвращает `true`, если вершины `polygon` упорядочены по часовой стрелке, в противном случае возвращает `false`.
**Примечание:** Предполагается декартова система координат, где `+x` — справа, а `+y` — сверху. При использовании экранных координат (`+y` — снизу), результат необходимо будет перевернуть (т. е. результат `true` будет указывать против часовой стрелки).

<a id="entry-d8139ea1cde2e6"></a>

### `line_intersects_line(from_a: Vector2, dir_a: Vector2, from_b: Vector2, dir_b: Vector2) → Variant`

[core_bind.cpp, строка 930](../source/core/4d5744a7510ae3.html#f118) · [geometry_2d.h, строка 172](../source/core/c9efd28401ac18.html#f8)

Возвращает точку пересечения двух прямых (`from_a`, `dir_a`) и (`from_b`, `dir_b`). Возвращает [Vector2](type-Vector2.md) или `null`, если прямые параллельны.
`from` и `dir` — это *не* конечные точки отрезка или луча, а наклон (`dir`) и известная точка (`from`) на этой прямой. Чтобы получить точку пересечения двух отрезков, используйте `segment_intersects_segment`.



```gdscript
var from_a = Vector2.ZERO
var dir_a = Vector2.RIGHT
var from_b = Vector2.DOWN

# Возвращает Vector2(1, 0)
Geometry2D.line_intersects_line(from_a, dir_a, from_b, Vector2(1, -1))
# Возвращает Vector2(-1, 0)
Geometry2D.line_intersects_line(from_a, dir_a, from_b, Vector2(-1, -1))
# Возвращает null
Geometry2D.line_intersects_line(from_a, dir_a, from_b, Vector2.RIGHT)
```




```csharp
var fromA = Vector2.Zero;
var dirA = Vector2.Right;
var fromB = Vector2.Down;

// Возвращает new Vector2(1, 0)
Geometry2D.LineIntersectsLine(fromA, dirA, fromB, new Vector2(1, -1));
// Возвращает new Vector2(-1, 0)
Geometry2D.LineIntersectsLine(fromA, dirA, fromB, new Vector2(-1, -1));
// Возвращает null
Geometry2D.LineIntersectsLine(fromA, dirA, fromB, Vector2.Right);
```

<a id="entry-c3a6ad5764f542"></a>

### `make_atlas(sizes: PackedVector2Array) → Dictionary`

[geometry_2d.cpp, строка 139](../source/core/35680e030156e7.html#f5) · [core_bind.cpp, строка 1077](../source/core/4d5744a7510ae3.html#f137)

Учитывая массив [Vector2](type-Vector2.md), представляющий тайлы, создает атлас. Возвращаемый словарь имеет два ключа: `points` — это [PackedVector2Array](type-PackedVector2Array.md), который определяет позиции каждого тайла, и `size` содержит общий размер всего атласа как [Vector2i](type-Vector2i.md).

<a id="entry-84320e1c80ac47"></a>

### `merge_polygons(polygon_a: PackedVector2Array, polygon_b: PackedVector2Array) → PackedVector2Array[]`

[core_bind.cpp, строка 989](../source/core/4d5744a7510ae3.html#f129) · [geometry_2d.h, строка 307](../source/core/c9efd28401ac18.html#f14)

Объединяет (комбинирует) `polygon_a` и `polygon_b` и возвращает массив объединенных полигонов. Это выполняет `OPERATION_UNION` между полигонами.
Операция может привести к образованию внешнего полигона (границы) и нескольких внутренних полигонов (отверстий), которые можно различить, вызвав `is_polygon_clockwise`.

<a id="entry-c2db1ae7eca9f7"></a>

### `offset_polygon(polygon: PackedVector2Array, delta: float, join_type: int = 0) → PackedVector2Array[]`

[core_bind.cpp, строка 1055](../source/core/4d5744a7510ae3.html#f135) · [geometry_2d.h, строка 331](../source/core/c9efd28401ac18.html#f20)

Аргумент `join_type` · Перечисление `Geometry2D.PolyJoinType`

Раздувает или сдувает `polygon` на `delta` единиц (пикселей). Если `delta` положительно, то полигон растет наружу. Если `delta` отрицательно, то полигон сжимается внутрь. Возвращает массив полигонов, поскольку раздувание/сдувание может привести к появлению нескольких дискретных полигонов. Возвращает пустой массив, если `delta` отрицательно и его абсолютное значение приблизительно превышает минимальные размеры ограничивающего прямоугольника полигона.
Вершины каждого полигона будут округлены, как определено `join_type`.
Операция может привести к получению внешнего полигона (границы) и внутреннего полигона (отверстия), которые можно различить, вызвав `is_polygon_clockwise`.
**Примечание:** Чтобы переместить вершины полигона конкретно, умножьте их на [Transform2D](type-Transform2D.md):



```gdscript
var polygon = PackedVector2Array([Vector2(0, 0), Vector2(100, 0), Vector2(100, 100), Vector2(0, 100)])
var offset = Vector2(50, 50)
polygon = Transform2D(0, offset) * polygon
print(polygon) # Выводит [(50.0, 50.0), (150.0, 50.0), (150.0, 150.0), (50.0, 150.0)]
```




```csharp
Vector2[] polygon = [new Vector2(0, 0), new Vector2(100, 0), new Vector2(100, 100), new Vector2(0, 100)];
var offset = new Vector2(50, 50);
polygon = new Transform2D(0, offset) * polygon;
GD.Print((Variant)polygon); // Выводит [(50, 50), (150, 50), (150, 150), (50, 150)]
```

<a id="entry-460b8d5fcb54fc"></a>

### `offset_polyline(polyline: PackedVector2Array, delta: float, join_type: int = 0, end_type: int = 3) → PackedVector2Array[]`

[core_bind.cpp, строка 1066](../source/core/4d5744a7510ae3.html#f136) · [geometry_2d.h, строка 335](../source/core/c9efd28401ac18.html#f21)

Аргумент `join_type` · Перечисление `Geometry2D.PolyJoinType`

Аргумент `end_type` · Перечисление `Geometry2D.PolyEndType`

Раздувает или сдувает `polyline` на `delta` единиц (пикселей), создавая полигоны. Если `delta` положительно, полилиния растет наружу. Возвращает массив полигонов, поскольку раздувание/сдувание может привести к появлению нескольких дискретных полигонов. Если `delta` отрицательно, возвращает пустой массив.
Вершины каждого полигона будут округлены, как определено `join_type`.
Конечные точки каждого полигона будут округлены, как определено `end_type`.
В результате операции могут быть получены внешний полигон (граница) и внутренний полигон (отверстие), которые можно различить, вызвав `is_polygon_clockwise`.

<a id="entry-7d9f625ab4a99c"></a>

### `point_is_inside_triangle(point: Vector2, a: Vector2, b: Vector2, c: Vector2) → bool`

[core_bind.cpp, строка 954](../source/core/4d5744a7510ae3.html#f122)

Модификаторы `const`

Возвращает, если `point` находится внутри треугольника, заданного `a`, `b` и `c`.

<a id="entry-0900ec40f03cbd"></a>

### `segment_intersects_circle(segment_from: Vector2, segment_to: Vector2, circle_position: Vector2, circle_radius: float) → float`

[core_bind.cpp, строка 917](../source/core/4d5744a7510ae3.html#f116) · [geometry_2d.h, строка 231](../source/core/c9efd28401ac18.html#f12)

Учитывая 2D-сегмент (`segment_from`, `segment_to`), возвращает позицию на сегменте (как число от 0 до 1), в которой сегмент касается окружности, расположенной в позиции `circle_position` и имеющей радиус `circle_radius`. Если сегмент не пересекает окружность, возвращается -1 (это также имеет место, если линия, продолжающая сегмент, пересекает окружность, но не пересекает сегмент).

<a id="entry-c1c267fda905b5"></a>

### `segment_intersects_segment(from_a: Vector2, to_a: Vector2, from_b: Vector2, to_b: Vector2) → Variant`

[core_bind.cpp, строка 921](../source/core/4d5744a7510ae3.html#f117) · [geometry_2d.h, строка 188](../source/core/c9efd28401ac18.html#f10)

Проверяет, пересекаются ли два отрезка прямой, при этом отрезок `a` находится между `from_a` и `to_a`, а отрезок `b` — между `from_b` и `to_b`. Если отрезки пересекаются, точка пересечения возвращается в виде [Vector2](type-Vector2.md). Если пересечения нет, возвращается `null`.

<a id="entry-3f901b4480d424"></a>

### `triangulate_delaunay(points: PackedVector2Array) → PackedInt32Array`

[core_bind.cpp, строка 970](../source/core/4d5744a7510ae3.html#f126) · [geometry_2d.h, строка 341](../source/core/c9efd28401ac18.html#f22)

Триангулирует область, указанную дискретным набором `points`, таким образом, что ни одна точка не находится внутри описанной окружности любого полученного треугольника. Возвращает [PackedInt32Array](type-PackedInt32Array.md), где каждый треугольник состоит из трех последовательных индексов точек в `points` (т. е. возвращаемый массив будет иметь `n * 3` элементов, где `n` — количество найденных треугольников). Если триангуляция не удалась, возвращается пустой [PackedInt32Array](type-PackedInt32Array.md).

<a id="entry-d8c340816f9d19"></a>

### `triangulate_polygon(polygon: PackedVector2Array) → PackedInt32Array`

[core_bind.cpp, строка 966](../source/core/4d5744a7510ae3.html#f125) · [geometry_2d.h, строка 355](../source/core/c9efd28401ac18.html#f23)

Триангулирует многоугольник, указанный точками в `polygon`. Возвращает [PackedInt32Array](type-PackedInt32Array.md), где каждый треугольник состоит из трех последовательных индексов точек в `polygon` (т. е. возвращаемый массив будет иметь `n * 3` элементов, где `n` — количество найденных треугольников). Выходные треугольники всегда будут против часовой стрелки, а контур будет перевернут, если он по часовой стрелке. Если триангуляция не удалась, возвращается пустой [PackedInt32Array](type-PackedInt32Array.md).

## Константы и перечисления

<a id="entry-e4e95b63319b3f"></a>

### `OPERATION_UNION`

Значение `0` · Перечисление `PolyBooleanOperation`

Создайте области, в которых заполнены либо объектные, либо отсекающие полигоны (или и те, и другие).

<a id="entry-9a2fa6befc57f1"></a>

### `OPERATION_DIFFERENCE`

Значение `1` · Перечисление `PolyBooleanOperation`

Создайте области, в которых заполнены полигоны субъекта, за исключением областей, где заполнены полигоны обрезки.

<a id="entry-50ec1e433540af"></a>

### `OPERATION_INTERSECTION`

Значение `2` · Перечисление `PolyBooleanOperation`

Создайте области, в которых заполнены как полигоны объекта, так и полигоны клипа.

<a id="entry-3d23e516c5be44"></a>

### `OPERATION_XOR`

Значение `3` · Перечисление `PolyBooleanOperation`

Создавайте области, в которых заполнены либо полигоны объекта, либо полигоны обрезки, но не области, в которых заполнены оба полигона.

<a id="entry-f903623214e018"></a>

### `JOIN_SQUARE`

Значение `0` · Перечисление `PolyJoinType`

Возведение в квадрат применяется равномерно ко всем выпуклым ребрам при `1 * delta`.

<a id="entry-5eafeec25282ef"></a>

### `JOIN_ROUND`

Значение `1` · Перечисление `PolyJoinType`

Хотя сглаженные траектории никогда не могут идеально описывать дугу, они аппроксимируются серией хорд дуг.

<a id="entry-f939b476d72867"></a>

### `JOIN_MITER`

Значение `2` · Перечисление `PolyJoinType`

Существует необходимый предел для соединений под углом, поскольку смещение кромок, которые соединяются под очень острыми углами, приведет к образованию чрезмерно длинных и узких «шипов». Для любого соединения кромок, если смещение под углом превышает максимальное расстояние, применяется «квадратное» соединение.

<a id="entry-99b9e21300bda3"></a>

### `END_POLYGON`

Значение `0` · Перечисление `PolyEndType`

Конечные точки соединяются с использованием значения `PolyJoinType`, а путь заполняется в виде многоугольника.

<a id="entry-d94c29b97f70fc"></a>

### `END_JOINED`

Значение `1` · Перечисление `PolyEndType`

Конечные точки соединяются с использованием значения `PolyJoinType`, а путь заполняется в виде полилинии.

<a id="entry-a315fb23d2dd33"></a>

### `END_BUTT`

Значение `2` · Перечисление `PolyEndType`

Конечные точки имеют квадратную форму и не имеют расширения.

<a id="entry-6671b82f2ea2a2"></a>

### `END_SQUARE`

Значение `3` · Перечисление `PolyEndType`

Конечные точки возводятся в квадрат и расширяются на единицы `delta`.

<a id="entry-ce9735379fdac6"></a>

### `END_ROUND`

Значение `4` · Перечисление `PolyEndType`

Конечные точки округляются и расширяются на единицы `delta`.

## Реализация в исходниках

- [core/math/geometry_2d.cpp](../source/core/35680e030156e7.html)
- [core/math/geometry_2d.h](../source/core/c9efd28401ac18.html)
