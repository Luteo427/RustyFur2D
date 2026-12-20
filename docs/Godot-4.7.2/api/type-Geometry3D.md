# Geometry3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Geometry3D.xml)

Предоставляет методы для некоторых распространенных трехмерных геометрических операций.

Предоставляет набор вспомогательных функций для создания геометрических фигур, вычисления пересечений между фигурами и обработки различных других геометрических операций в 3D.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-6c5250b2bda21b"></a>

### `build_box_planes(extents: Vector3) → Plane[]`

[core_bind.cpp, строка 1183](../source/core/4d5744a7510ae3.html#f142) · [geometry_3d.cpp, строка 727](../source/core/56f59dd724cf57.html#f11)

Возвращает массив с 6 [Plane](type-Plane.md), которые описывают стороны коробки с центром в начале координат. Размер коробки определяется `extents`, который представляет один (положительный) угол коробки (т. е. половину ее фактического размера).

<a id="entry-87922664170dde"></a>

### `build_capsule_planes(radius: float, height: float, sides: int, lats: int, axis: int = 2) → Plane[]`

[core_bind.cpp, строка 1193](../source/core/4d5744a7510ae3.html#f144) · [geometry_3d.cpp, строка 794](../source/core/56f59dd724cf57.html#f14)

Аргумент `axis` · Перечисление `Vector3.Axis`

Возвращает массив [Plane](type-Plane.md), тесно ограничивающих граненую капсулу с центром в начале координат с радиусом `radius` и высотой `height`. Параметр `sides` определяет, сколько плоскостей будет сгенерировано для боковой части капсулы, тогда как `lats` задает количество широтных шагов внизу и вверху капсулы. Параметр `axis` описывает ось, вдоль которой ориентирована капсула (0 для X, 1 для Y, 2 для Z).

<a id="entry-773a82f6bd5fbd"></a>

### `build_cylinder_planes(radius: float, height: float, sides: int, axis: int = 2) → Plane[]`

[core_bind.cpp, строка 1188](../source/core/4d5744a7510ae3.html#f143) · [geometry_3d.cpp, строка 740](../source/core/56f59dd724cf57.html#f12)

Аргумент `axis` · Перечисление `Vector3.Axis`

Возвращает массив [Plane](type-Plane.md), тесно ограничивающих граненый цилиндр с центром в начале координат с радиусом `radius` и высотой `height`. Параметр `sides` определяет, сколько плоскостей будет создано для круглой части цилиндра. Параметр `axis` описывает ось, вдоль которой ориентирован цилиндр (0 для X, 1 для Y, 2 для Z).

<a id="entry-f9df0be3f61062"></a>

### `clip_polygon(points: PackedVector3Array, plane: Plane) → PackedVector3Array`

[geometry_3d.h, строка 485](../source/core/30db1b5d2db292.html#f12) · [core_bind.cpp, строка 1276](../source/core/4d5744a7510ae3.html#f154)

Обрезает многоугольник, определенный точками в `points`, относительно `plane` и возвращает точки обрезанного многоугольника.

<a id="entry-6d893673ba40b0"></a>

### `compute_convex_mesh_points(planes: Plane[]) → PackedVector3Array`

[core_bind.cpp, строка 1172](../source/core/4d5744a7510ae3.html#f141) · [geometry_3d.cpp, строка 826](../source/core/56f59dd724cf57.html#f15)

Вычисляет и возвращает все вершинные точки выпуклой фигуры, заданной массивом `planes`.

<a id="entry-dbc3babd353d7e"></a>

### `get_closest_point_to_segment(point: Vector3, s1: Vector3, s2: Vector3) → Vector3`

[geometry_3d.h, строка 333](../source/core/30db1b5d2db292.html#f5) · [geometry_3d.h, строка 353](../source/core/30db1b5d2db292.html#f6) · [core_bind.cpp, строка 1205](../source/core/4d5744a7510ae3.html#f146)

Возвращает 3D-точку на 3D-сегменте (`s1`, `s2`), которая находится ближе всего к `point`. Возвращаемая точка всегда будет находиться внутри указанного сегмента.

<a id="entry-c03373f0a89def"></a>

### `get_closest_point_to_segment_uncapped(point: Vector3, s1: Vector3, s2: Vector3) → Vector3`

[geometry_3d.h, строка 358](../source/core/30db1b5d2db292.html#f7) · [geometry_3d.h, строка 372](../source/core/30db1b5d2db292.html#f8) · [core_bind.cpp, строка 1209](../source/core/4d5744a7510ae3.html#f147)

Возвращает 3D-точку на 3D-линии, определенной (`s1`, `s2`), которая находится ближе всего к `point`. Возвращаемая точка может находиться внутри сегмента (`s1`, `s2`) или за его пределами, т. е. где-то на линии, выходящей из сегмента.

<a id="entry-c543ac0bd25e36"></a>

### `get_closest_points_between_segments(p1: Vector3, p2: Vector3, q1: Vector3, q2: Vector3) → PackedVector3Array`

[core_bind.cpp, строка 1198](../source/core/4d5744a7510ae3.html#f145) · [geometry_3d.cpp, строка 35](../source/core/56f59dd724cf57.html#f0)

Учитывая два 3D-сегмента (`p1`, `p2`) и (`q1`, `q2`), находит те две точки на двух сегментах, которые находятся ближе всего друг к другу. Возвращает [PackedVector3Array](type-PackedVector3Array.md), который содержит эту точку на (`p1`, `p2`), а также сопутствующую точку на (`q1`, `q2`).

<a id="entry-5cf72011ba0891"></a>

### `get_triangle_barycentric_coords(point: Vector3, a: Vector3, b: Vector3, c: Vector3) → Vector3`

[core_bind.cpp, строка 1213](../source/core/4d5744a7510ae3.html#f148)

Возвращает [Vector3](type-Vector3.md), содержащий веса, основанные на том, насколько близко 3D-позиция (`point`) находится к различным вершинам треугольника (`a`, `b` и `c`). Это полезно для интерполяции между данными различных вершин в треугольнике. Одним из примеров использования является использование этого для плавного вращения по сетке вместо того, чтобы полагаться исключительно на нормали граней.
[Вот более подробное объяснение барицентрических координат.](https://en.wikipedia.org/wiki/Barycentric_coordinate_system)

<a id="entry-d50060c42f844f"></a>

### `ray_intersects_triangle(from: Vector3, dir: Vector3, a: Vector3, b: Vector3, c: Vector3) → Variant`

[geometry_3d.h, строка 44](../source/core/30db1b5d2db292.html#f0) · [core_bind.cpp, строка 1218](../source/core/4d5744a7510ae3.html#f149)

Проверяет, пересекает ли 3D-луч, начинающийся в `from` с направлением `dir`, с треугольником, заданным `a`, `b` и `c`. Если да, возвращает точку пересечения как [Vector3](type-Vector3.md). Если пересечения не происходит, возвращает `null`.

<a id="entry-450e50bb9f6381"></a>

### `segment_intersects_convex(from: Vector3, to: Vector3, planes: Plane[]) → PackedVector3Array`

[geometry_3d.h, строка 276](../source/core/30db1b5d2db292.html#f4) · [core_bind.cpp, строка 1262](../source/core/4d5744a7510ae3.html#f153)

Учитывая выпуклую оболочку, определенную через [Plane](type-Plane.md)-ы в массиве `planes`, проверяет, пересекается ли сегмент (`from`, `to`) с этой оболочкой. Если пересечение найдено, возвращает [PackedVector3Array](type-PackedVector3Array.md), содержащий точку пересечения и нормаль оболочки. В противном случае возвращает пустой массив.

<a id="entry-fc68275218ebf7"></a>

### `segment_intersects_cylinder(from: Vector3, to: Vector3, height: float, radius: float) → PackedVector3Array`

[geometry_3d.h, строка 166](../source/core/30db1b5d2db292.html#f3) · [core_bind.cpp, строка 1249](../source/core/4d5744a7510ae3.html#f152)

Проверяет, пересекает ли сегмент (`from`, `to`) цилиндр с высотой `height`, центрированный в начале координат и имеющий радиус `radius`. Если нет, возвращает пустой [PackedVector3Array](type-PackedVector3Array.md). Если пересечение имеет место, возвращаемый массив содержит точку пересечения и нормаль цилиндра в точке пересечения.

<a id="entry-d9b520a807d9bd"></a>

### `segment_intersects_sphere(from: Vector3, to: Vector3, sphere_position: Vector3, sphere_radius: float) → PackedVector3Array`

[geometry_3d.h, строка 125](../source/core/30db1b5d2db292.html#f2) · [core_bind.cpp, строка 1236](../source/core/4d5744a7510ae3.html#f151)

Проверяет, пересекает ли сегмент (`from`, `to`) сферу, расположенную в `spheric_position` и имеющую радиус `spheric_radius`. Если нет, возвращает пустой [PackedVector3Array](type-PackedVector3Array.md). Если да, возвращает [PackedVector3Array](type-PackedVector3Array.md), содержащий точку пересечения и нормаль сферы в точке пересечения.

<a id="entry-dc923f91aa13d7"></a>

### `segment_intersects_triangle(from: Vector3, to: Vector3, a: Vector3, b: Vector3, c: Vector3) → Variant`

[geometry_3d.h, строка 84](../source/core/30db1b5d2db292.html#f1) · [core_bind.cpp, строка 1227](../source/core/4d5744a7510ae3.html#f150)

Проверяет, пересекает ли сегмент (`from`, `to`) треугольник `a`, `b`, `c`. Если да, возвращает точку пересечения как [Vector3](type-Vector3.md). Если пересечения не происходит, возвращает `null`.

<a id="entry-883338fdda28e3"></a>

### `tetrahedralize_delaunay(points: PackedVector3Array) → PackedInt32Array`

[geometry_3d.h, строка 557](../source/core/30db1b5d2db292.html#f13) · [core_bind.cpp, строка 1280](../source/core/4d5744a7510ae3.html#f155)

Тетраэдрализует объем, заданный дискретным набором `points` в трехмерном пространстве, гарантируя, что ни одна точка не лежит внутри описанной сферы любого полученного тетраэдра. Метод возвращает [PackedInt32Array](type-PackedInt32Array.md), где каждый тетраэдр состоит из четырех последовательных индексов точек в массиве `points` (что приводит к массиву с `n * 4` элементами, где `n` — количество найденных тетраэдров). Если тетраэдрализация не удалась, возвращается пустой [PackedInt32Array](type-PackedInt32Array.md).

## Реализация в исходниках

- [core/math/geometry_3d.cpp](../source/core/56f59dd724cf57.html)
- [core/math/geometry_3d.h](../source/core/30db1b5d2db292.html)
- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
