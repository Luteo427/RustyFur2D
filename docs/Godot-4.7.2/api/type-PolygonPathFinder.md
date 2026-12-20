# PolygonPathFinder

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PolygonPathFinder.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1bb143493a5f7a"></a>

### `find_path(from: Vector2, to: Vector2) → PackedVector2Array`

[polygon_path_finder.cpp, строка 132](../source/scene/bcba3c09c0de2a.html#f2)

Ищет путь внутри заданной полигональной области от начальной до конечной точки и возвращает последовательность точек.

<a id="entry-099404434eb1e3"></a>

### `get_bounds() → Rect2`

[polygon_path_finder.cpp, строка 524](../source/scene/bcba3c09c0de2a.html#f8)

Модификаторы `const`

Возвращает охватывающий прямоугольник области поиска пути.

<a id="entry-0a5b5dd14dc1db"></a>

### `get_closest_point(point: Vector2) → Vector2`

[polygon_path_finder.cpp, строка 486](../source/scene/bcba3c09c0de2a.html#f6)

Модификаторы `const`

Перебирает рёбра области и возвращает ближайшую к переданной позиции точку на одном из отрезков границы.

<a id="entry-ffc393a7c1a795"></a>

### `get_intersections(from: Vector2, to: Vector2) → PackedVector2Array`

[polygon_path_finder.cpp, строка 508](../source/scene/bcba3c09c0de2a.html#f7)

Модификаторы `const`

Вычисляет точки пересечения указанного отрезка с границей области.

<a id="entry-f1b4d0c3f8e428"></a>

### `get_point_penalty(idx: int) → float`

[polygon_path_finder.cpp, строка 533](../source/scene/bcba3c09c0de2a.html#f10)

Модификаторы `const`

Возвращает дополнительную стоимость прохождения через вершину с указанным индексом.

<a id="entry-7fd8cde1fde00b"></a>

### `is_point_inside(point: Vector2) → bool`

[polygon_path_finder.cpp, строка 482](../source/scene/bcba3c09c0de2a.html#f5)

Модификаторы `const`

Возвращает `true`, если `point` попадает внутрь области многоугольника.



```gdscript
var polygon_path_finder = PolygonPathFinder.new()
var points = [Vector2(0.0, 0.0), Vector2(1.0, 0.0), Vector2(0.0, 1.0)]
var connections = [0, 1, 1, 2, 2, 0]
polygon_path_finder.setup(points, connections)
print(polygon_path_finder.is_point_inside(Vector2(0.2, 0.2))) # Выводит true
print(polygon_path_finder.is_point_inside(Vector2(1.0, 1.0))) # Выводит false
```




```csharp
var polygonPathFinder = new PolygonPathFinder();
Vector2[] points =
[
	new Vector2(0.0f, 0.0f),
	new Vector2(1.0f, 0.0f),
	new Vector2(0.0f, 1.0f)
];
int[] connections = [0, 1, 1, 2, 2, 0];
polygonPathFinder.Setup(points, connections);
GD.Print(polygonPathFinder.IsPointInside(new Vector2(0.2f, 0.2f))); // Выводит True
GD.Print(polygonPathFinder.IsPointInside(new Vector2(1.0f, 1.0f))); // Выводит False
```

<a id="entry-38f5ec82d116d7"></a>

### `set_point_penalty(idx: int, penalty: float) → void`

[polygon_path_finder.cpp, строка 528](../source/scene/bcba3c09c0de2a.html#f9)

Задаёт дополнительную стоимость вершины, которую алгоритм учитывает при выборе маршрута.

<a id="entry-ee8fcf5896bcb3"></a>

### `setup(points: PackedVector2Array, connections: PackedInt32Array) → void`

[polygon_path_finder.cpp, строка 53](../source/scene/bcba3c09c0de2a.html#f1)

Устанавливает [PolygonPathFinder](type-PolygonPathFinder.md) с массивом точек, которые определяют вершины многоугольника, и массивом индексов, которые определяют ребра многоугольника.
Длина `connections` должна быть четной, возвращает ошибку, если нечетная.



```gdscript
var polygon_path_finder = PolygonPathFinder.new()
var points = [Vector2(0.0, 0.0), Vector2(1.0, 0.0), Vector2(0.0, 1.0)]
var connections = [0, 1, 1, 2, 2, 0]
polygon_path_finder.setup(points, connections)
```




```csharp
var polygonPathFinder = new PolygonPathFinder();
Vector2[] points =
[
	new Vector2(0.0f, 0.0f),
	new Vector2(1.0f, 0.0f),
	new Vector2(0.0f, 1.0f)
];
int[] connections = [0, 1, 1, 2, 2, 0];
polygonPathFinder.Setup(points, connections);
```

## Реализация в исходниках

- [scene/resources/2d/polygon_path_finder.cpp](../source/scene/bcba3c09c0de2a.html)
