# AStar3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AStar3D.xml)

Реализация A* для поиска кратчайшего пути между двумя вершинами связного графа в трехмерном пространстве.

A* (звезда) — это компьютерный алгоритм, используемый в поиске пути и обходе графа, процессе построения коротких путей между вершинами (точками), проходящих через заданный набор ребер (сегментов). Он широко используется благодаря своей производительности и точности. Реализация Godot's A* по умолчанию использует точки в трехмерном пространстве и евклидовы расстояния.
Вы должны вручную добавлять точки с помощью `add_point` и вручную создавать сегменты с помощью `connect_points`. После этого вы можете проверить, есть ли путь между двумя точками, с помощью функции `are_points_connected`, получить путь, содержащий индексы, с помощью `get_id_path` или путь, содержащий фактические координаты, с помощью `get_point_path`.
Также возможно использовать неевклидовы расстояния. Для этого создайте скрипт, который расширяет [AStar3D](type-AStar3D.md) и переопределяет методы `_compute_cost` и `_estimate_cost`. Оба должны принимать два идентификатора точек и возвращать расстояние между соответствующими точками.
**Пример:** Используйте Манхэттенское (Manhattan) расстояние вместо евклидова расстояния:



```gdscript
class_name MyAStar3D
extends AStar3D

func _compute_cost(u, v):
	var u_pos = get_point_position(u)
	var v_pos = get_point_position(v)
	return abs(u_pos.x - v_pos.x) + abs(u_pos.y - v_pos.y) + abs(u_pos.z - v_pos.z)

func _estimate_cost(u, v):
	var u_pos = get_point_position(u)
	var v_pos = get_point_position(v)
	return abs(u_pos.x - v_pos.x) + abs(u_pos.y - v_pos.y) + abs(u_pos.z - v_pos.z)
```




```csharp
using Godot;

[GlobalClass]
public partial class MyAStar3D : AStar3D
{
	public override float _ComputeCost(long fromId, long toId)
	{
		Vector3 fromPoint = GetPointPosition(fromId);
		Vector3 toPoint = GetPointPosition(toId);

		return Mathf.Abs(fromPoint.X - toPoint.X) + Mathf.Abs(fromPoint.Y - toPoint.Y) + Mathf.Abs(fromPoint.Z - toPoint.Z);
	}

	public override float _EstimateCost(long fromId, long toId)
	{
		Vector3 fromPoint = GetPointPosition(fromId);
		Vector3 toPoint = GetPointPosition(toId);
		return Mathf.Abs(fromPoint.X - toPoint.X) + Mathf.Abs(fromPoint.Y - toPoint.Y) + Mathf.Abs(fromPoint.Z - toPoint.Z);
	}
}
```



`_estimate_cost` должен возвращать нижнюю границу расстояния, т. е. `_estimate_cost(u, v) <= _compute_cost(u, v)`. Это служит подсказкой для алгоритма, поскольку пользовательский `_compute_cost` может быть вычислительно интенсивным. Если это не так, заставьте `_estimate_cost` возвращать то же значение, что и `_compute_cost`, чтобы предоставить алгоритму наиболее точную информацию.
Если используются методы по умолчанию `_estimate_cost` и `_compute_cost` или если предоставленный метод `_estimate_cost` возвращает нижнюю границу стоимости, то пути, возвращаемые A*, будут путями с наименьшей стоимостью. Здесь стоимость пути равна сумме результатов `_compute_cost` всех сегментов в пути, умноженных на `weight_scale`s конечных точек соответствующих сегментов. Если используются методы по умолчанию и `weight_scale`s всех точек установлены на `1.0`, то это равно сумме евклидовых расстояний всех сегментов в пути.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-fbb490882ee3c4"></a>

### `_compute_cost(from_id: int, to_id: int) → float`

[a_star.cpp, строка 412](../source/core/c5cef4bba4136d.html#f21)

Модификаторы `virtual const`

Вызывается при вычислении стоимости между двумя соединенными точками.
Обратите внимание, что эта функция скрыта в классе по умолчанию [AStar3D](type-AStar3D.md).

<a id="entry-8e5588e0543677"></a>

### `_estimate_cost(from_id: int, end_id: int) → float`

[a_star.cpp, строка 395](../source/core/c5cef4bba4136d.html#f20)

Модификаторы `virtual const`

Вызывается при оценке стоимости между точкой и конечной точкой пути.
Обратите внимание, что эта функция скрыта в классе по умолчанию [AStar3D](type-AStar3D.md).

<a id="entry-1a1cef169ba254"></a>

### `_filter_neighbor(from_id: int, neighbor_id: int) → bool`

Модификаторы `virtual const`

Вызывается, когда соседняя точка входит в обработку и если `neighbor_filter_enabled` имеет значение `true`. Если возвращается значение `true`, точка не будет обработана.
Обратите внимание, что эта функция скрыта в классе [AStar3D](type-AStar3D.md) по умолчанию.

<a id="entry-07f2c42272bb9c"></a>

### `add_point(id: int, position: Vector3, weight_scale: float = 1.0) → void`

[a_star.cpp, строка 49](../source/core/c5cef4bba4136d.html#f1)

Добавляет новую точку в указанной позиции с указанным идентификатором. `id` должен быть 0 или больше, а `weight_scale` должен быть 0.0 или больше.
`weight_scale` умножается на результат `_compute_cost` при определении общей стоимости перемещения по сегменту от соседней точки до этой точки. Таким образом, при прочих равных условиях алгоритм предпочитает точки с меньшими `weight_scale` для формирования пути.



```gdscript
var astar = AStar3D.new()
astar.add_point(1, Vector3(1, 0, 0), 4) # Adds the point (1, 0, 0) with weight_scale 4 and id 1
```




```csharp
var astar = new AStar3D();
astar.AddPoint(1, new Vector3(1, 0, 0), 4); // Adds the point (1, 0, 0) with weight_scale 4 and id 1
```



Если точка для указанного `id` уже существует, ее положение и шкала веса обновляются до указанных значений.

<a id="entry-bfc7eec99dc4ce"></a>

### `are_points_connected(id: int, to_id: int, bidirectional: bool = true) → bool`

[a_star.cpp, строка 232](../source/core/c5cef4bba4136d.html#f12)

Модификаторы `const`

Возвращает, соединены ли две заданные точки напрямую сегментом. Если `bidirectional` равен `false`, возвращает, возможно ли движение из `id` в `to_id` через этот сегмент.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[a_star.cpp, строка 240](../source/core/c5cef4bba4136d.html#f13)

Очищает все точки и сегменты.

<a id="entry-1d177721039c89"></a>

### `connect_points(id: int, to_id: int, bidirectional: bool = true) → void`

[a_star.cpp, строка 127](../source/core/c5cef4bba4136d.html#f7)

Создает сегмент между заданными точками. Если `bidirectional` равен `false`, разрешено только движение от `id` до `to_id`, но не в обратном направлении.



```gdscript
var astar = AStar3D.new()
astar.add_point(1, Vector3(1, 1, 0))
astar.add_point(2, Vector3(0, 5, 0))
astar.connect_points(1, 2, false)
```




```csharp
var astar = new AStar3D();
astar.AddPoint(1, new Vector3(1, 1, 0));
astar.AddPoint(2, new Vector3(0, 5, 0));
astar.ConnectPoints(1, 2, false);
```

<a id="entry-035fad2cb8bbe9"></a>

### `disconnect_points(id: int, to_id: int, bidirectional: bool = true) → void`

[a_star.cpp, строка 165](../source/core/c5cef4bba4136d.html#f8)

Удаляет сегмент между заданными точками. Если `bidirectional` равен `false`, предотвращается только движение от `id` до `to_id`, и возможно остается однонаправленный сегмент.

<a id="entry-9cdcdc901a6eda"></a>

### `get_available_point_id() → int`

[a_star.cpp, строка 37](../source/core/c5cef4bba4136d.html#f0)

Модификаторы `const`

Возвращает следующий доступный идентификатор точки без связанной с ним точки.

<a id="entry-5d6bc6c47577a0"></a>

### `get_closest_point(to_position: Vector3, include_disabled: bool = false) → int`

[a_star.cpp, строка 262](../source/core/c5cef4bba4136d.html#f17)

Модификаторы `const`

Возвращает идентификатор ближайшей точки к `to_position`, при необходимости принимая во внимание отключенные точки. Возвращает `-1`, если в пуле точек нет точек.
**Примечание:** Если несколько точек являются ближайшими к `to_position`, будет возвращена точка с наименьшим идентификатором, что гарантирует детерминированный результат.

<a id="entry-7d18429c0cbf5a"></a>

### `get_closest_position_in_segment(to_position: Vector3) → Vector3`

[a_star.cpp, строка 287](../source/core/c5cef4bba4136d.html#f18)

Модификаторы `const`

Возвращает ближайшую позицию к `to_position`, которая находится внутри сегмента между двумя соединенными точками.



```gdscript
var astar = AStar3D.new()
astar.add_point(1, Vector3(0, 0, 0))
astar.add_point(2, Vector3(0, 5, 0))
astar.connect_points(1, 2)
var res = astar.get_closest_position_in_segment(Vector3(3, 3, 0)) # Returns (0, 3, 0)
```




```csharp
var astar = new AStar3D();
astar.AddPoint(1, new Vector3(0, 0, 0));
astar.AddPoint(2, new Vector3(0, 5, 0));
astar.ConnectPoints(1, 2);
Vector3 res = astar.GetClosestPositionInSegment(new Vector3(3, 3, 0)); // Returns (0, 3, 0)
```



Результат находится в сегменте, который идет от `y = 0` до `y = 5`. Это ближайшая позиция в сегменте к заданной точке.

<a id="entry-4534c72ee2e892"></a>

### `get_id_path(from_id: int, to_id: int, allow_partial_path: bool = false) → PackedInt64Array`

[a_star.cpp, строка 477](../source/core/c5cef4bba4136d.html#f23)

Возвращает массив с идентификаторами точек, образующих путь, найденный AStar3D между заданными точками. Массив упорядочен от начальной точки до конечной точки пути.
Если параметр `from_id` point отключен, возвращает пустой массив (даже если `from_id == to_id`).
Если параметр `from_id` point не отключен, то нет допустимого пути к цели, и параметр `allow_partial_path` равен `true`, возвращает путь к ближайшей к цели точке, до которой можно добраться.
**Примечание:** Когда `allow_partial_path` равен `true` и параметр `to_id` отключен, поиск может занять необычно много времени.



```gdscript
var astar = AStar3D.new()
astar.add_point(1, Vector3(0, 0, 0))
astar.add_point(2, Vector3(0, 1, 0), 1) # Вес по умолчанию равен 1.
astar.add_point(3, Vector3(1, 1, 0))
astar.add_point(4, Vector3(2, 0, 0))

astar.connect_points(1, 2, false)
astar.connect_points(2, 3, false)
astar.connect_points(4, 3, false)
astar.connect_points(1, 4, false)

var res = astar.get_id_path(1, 3) # Возвращает [1, 2, 3]
```




```csharp
var astar = new AStar3D();
astar.AddPoint(1, new Vector3(0, 0, 0));
astar.AddPoint(2, new Vector3(0, 1, 0), 1); // Вес по умолчанию равен 1.
astar.AddPoint(3, new Vector3(1, 1, 0));
astar.AddPoint(4, new Vector3(2, 0, 0));
astar.ConnectPoints(1, 2, false);
astar.ConnectPoints(2, 3, false);
astar.ConnectPoints(4, 3, false);
astar.ConnectPoints(1, 4, false);
long[] res = astar.GetIdPath(1, 3); // Возвращает [1, 2, 3]
```



Если изменить вес второй точки на 3, то результатом будет `[1, 4, 3]`, потому что теперь, несмотря на большую длину пути, пройти через точку 4 «легче», чем через точку 2.

<a id="entry-36124981f2a90c"></a>

### `get_point_capacity() → int`

[a_star.cpp, строка 253](../source/core/c5cef4bba4136d.html#f15)

Модификаторы `const`

Возвращает емкость структуры, поддерживающей точки, полезно в сочетании с `reserve_space`.

<a id="entry-ea3a1698610b60"></a>

### `get_point_connections(id: int) → PackedInt64Array`

[a_star.cpp, строка 219](../source/core/c5cef4bba4136d.html#f11)

Возвращает массив с идентификаторами точек, образующих соединение с заданной точкой.



```gdscript
var astar = AStar3D.new()
astar.add_point(1, Vector3(0, 0, 0))
astar.add_point(2, Vector3(0, 1, 0))
astar.add_point(3, Vector3(1, 1, 0))
astar.add_point(4, Vector3(2, 0, 0))

astar.connect_points(1, 2, true)
astar.connect_points(1, 3, true)

var neighbors = astar.get_point_connections(1) # Returns [2, 3]
```




```csharp
var astar = new AStar3D();
astar.AddPoint(1, new Vector3(0, 0, 0));
astar.AddPoint(2, new Vector3(0, 1, 0));
astar.AddPoint(3, new Vector3(1, 1, 0));
astar.AddPoint(4, new Vector3(2, 0, 0));
astar.ConnectPoints(1, 2, true);
astar.ConnectPoints(1, 3, true);

long[] neighbors = astar.GetPointConnections(1); // Returns [2, 3]
```

<a id="entry-2343ebf51d6402"></a>

### `get_point_count() → int`

[a_star.cpp, строка 249](../source/core/c5cef4bba4136d.html#f14)

Модификаторы `const`

Возвращает текущее количество баллов в пуле баллов.

<a id="entry-361081c7296436"></a>

### `get_point_ids() → PackedInt64Array`

[a_star.cpp, строка 209](../source/core/c5cef4bba4136d.html#f10)

Возвращает массив всех идентификаторов точек.

<a id="entry-f62d1a126519b9"></a>

### `get_point_path(from_id: int, to_id: int, allow_partial_path: bool = false) → PackedVector3Array`

[a_star.cpp, строка 429](../source/core/c5cef4bba4136d.html#f22)

Возвращает массив точек, находящихся на пути, найденном AStar3D между заданными точками. Массив упорядочен от начальной точки до конечной точки пути.
Если параметр `from_id` point отключен, возвращает пустой массив (даже если `from_id == to_id`).
Если параметр `from_id` point не отключен, то нет допустимого пути к цели, и параметр `allow_partial_path` равен `true`, возвращает путь к точке, ближайшей к цели, до которой можно добраться.
**Примечание:** Этот метод не является потокобезопасным; его можно использовать только из одного потока одновременно. Рекомендуется использовать [Mutex](type-Mutex.md) для обеспечения эксклюзивного доступа к одному потоку во избежание состояний гонки.
Кроме того, когда `allow_partial_path` равен `true` и параметр `to_id` отключен, поиск может занять необычно много времени.

<a id="entry-11e577734cee02"></a>

### `get_point_position(id: int) → Vector3`

[a_star.cpp, строка 72](../source/core/c5cef4bba4136d.html#f2)

Модификаторы `const`

Возвращает положение точки, связанной с указанным `id`.

<a id="entry-99ec387ca6f7cf"></a>

### `get_point_weight_scale(id: int) → float`

[a_star.cpp, строка 86](../source/core/c5cef4bba4136d.html#f4)

Модификаторы `const`

Возвращает весовую шкалу точки, связанной с указанным `id`.

<a id="entry-27a766dc245ff5"></a>

### `has_point(id: int) → bool`

[a_star.cpp, строка 205](../source/core/c5cef4bba4136d.html#f9)

Модификаторы `const`

Возвращает, существует ли точка, связанная с указанным `id`.

<a id="entry-a80a9cd21c0311"></a>

### `is_point_disabled(id: int) → bool`

[a_star.cpp, строка 541](../source/core/c5cef4bba4136d.html#f27)

Модификаторы `const`

Возвращает, отключена ли точка для поиска пути. По умолчанию все точки включены.

<a id="entry-7973079fe3772f"></a>

### `remove_point(id: int) → void`

[a_star.cpp, строка 101](../source/core/c5cef4bba4136d.html#f6)

Удаляет точку, связанную с указанным `id`, из пула точек.

<a id="entry-3075c118a847d3"></a>

### `reserve_space(num_nodes: int) → void`

[a_star.cpp, строка 257](../source/core/c5cef4bba4136d.html#f16)

Резервирует внутреннее пространство для точек `num_nodes`. Полезно, если вы добавляете известное большое количество точек одновременно, например, точек на сетке.

<a id="entry-b272a5cbd0a6da"></a>

### `set_point_disabled(id: int, disabled: bool = true) → void`

[a_star.cpp, строка 533](../source/core/c5cef4bba4136d.html#f26)

Отключает или включает указанную точку для поиска пути. Полезно для создания временного препятствия.

<a id="entry-64d182d6bef99b"></a>

### `set_point_position(id: int, position: Vector3) → void`

[a_star.cpp, строка 79](../source/core/c5cef4bba4136d.html#f3)

Устанавливает `position` для точки с указанным `id`.

<a id="entry-5386250bd49a3c"></a>

### `set_point_weight_scale(id: int, weight_scale: float) → void`

[a_star.cpp, строка 93](../source/core/c5cef4bba4136d.html#f5)

Устанавливает `weight_scale` для точки с заданным `id`. `weight_scale` умножается на результат `_compute_cost` при определении общей стоимости перемещения по сегменту от соседней точки до этой точки.

## Свойства

<a id="entry-f39e96905f077c"></a>

### `neighbor_filter_enabled`

Тип `bool` · Запись `set_neighbor_filter_enabled` · Чтение `is_neighbor_filter_enabled` · По умолчанию `false`

Если `true`, то включается фильтрация соседей через `_filter_neighbor`.

## Дополнительные методы в дампе Windows

<a id="entry-f83464102b758c"></a>

### `set_neighbor_filter_enabled(enabled: bool) → void`

[a_star.cpp, строка 529](../source/core/c5cef4bba4136d.html#f25)

Записывает значение свойства `neighbor_filter_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-008c655b4af9fb"></a>

### `is_neighbor_filter_enabled() → bool`

[a_star.cpp, строка 525](../source/core/c5cef4bba4136d.html#f24)

Возвращает значение свойства `neighbor_filter_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/math/a_star.compat.inc](../source/core/61dd6ed35f5558.html)
- [core/math/a_star.cpp](../source/core/c5cef4bba4136d.html)
