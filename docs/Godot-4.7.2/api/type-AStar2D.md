# AStar2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AStar2D.xml)

Реализация A* для поиска кратчайшего пути между двумя вершинами связного графа в двумерном пространстве.

Реализация алгоритма A*, используемого для поиска кратчайшего пути между двумя вершинами на связном графе в двумерном пространстве.
Более подробное объяснение использования этого класса см. в [AStar3D](type-AStar3D.md). [AStar2D](type-AStar2D.md) — это оболочка для [AStar3D](type-AStar3D.md), которая обеспечивает двумерные координаты.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Grid-based Navigation with AStarGrid2D Demo](https://godotengine.org/asset-library/asset/2723)

## Методы

<a id="entry-fbb490882ee3c4"></a>

### `_compute_cost(from_id: int, to_id: int) → float`

[a_star.cpp, строка 706](../source/core/c5cef4bba4136d.html#f54)

Модификаторы `virtual const`

Вызывается при вычислении стоимости между двумя соединенными точками.
Обратите внимание, что эта функция скрыта в классе по умолчанию [AStar2D](type-AStar2D.md).

<a id="entry-8e5588e0543677"></a>

### `_estimate_cost(from_id: int, end_id: int) → float`

[a_star.cpp, строка 689](../source/core/c5cef4bba4136d.html#f53)

Модификаторы `virtual const`

Вызывается при оценке стоимости между точкой и конечной точкой пути.
Обратите внимание, что эта функция скрыта в классе по умолчанию [AStar2D](type-AStar2D.md).

<a id="entry-1a1cef169ba254"></a>

### `_filter_neighbor(from_id: int, neighbor_id: int) → bool`

Модификаторы `virtual const`

Вызывается, когда соседний элемент начинает обработку, и если `neighbor_filter_enabled` имеет значение `true`. Если возвращается значение `true`, точка не будет обработана.
Обратите внимание, что эта функция скрыта в классе [AStar2D](type-AStar2D.md) по умолчанию.

<a id="entry-a095307efe1bc6"></a>

### `add_point(id: int, position: Vector2, weight_scale: float = 1.0) → void`

[a_star.cpp, строка 599](../source/core/c5cef4bba4136d.html#f31)

Добавляет новую точку в указанной позиции с указанным идентификатором. `id` должен быть 0 или больше, а `weight_scale` должен быть 0.0 или больше.
`weight_scale` умножается на результат `_compute_cost` при определении общей стоимости перемещения по сегменту от соседней точки до этой точки. Таким образом, при прочих равных условиях алгоритм предпочитает точки с меньшими `weight_scale` для формирования пути.



```gdscript
var astar = AStar2D.new()
astar.add_point(1, Vector2(1, 0), 4) # Adds the point (1, 0) with weight_scale 4 and id 1
```




```csharp
var astar = new AStar2D();
astar.AddPoint(1, new Vector2(1, 0), 4); // Adds the point (1, 0) with weight_scale 4 and id 1
```



Если точка для указанного `id` уже существует, ее положение и шкала веса обновляются до указанных значений.

<a id="entry-bfc7eec99dc4ce"></a>

### `are_points_connected(id: int, to_id: int, bidirectional: bool = true) → bool`

[a_star.cpp, строка 660](../source/core/c5cef4bba4136d.html#f46)

Модификаторы `const`

Возвращает, есть ли соединение/сегмент между заданными точками. Если `bidirectional` равен `false`, возвращает, возможно ли движение от `id` до `to_id` через этот сегмент.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[a_star.cpp, строка 672](../source/core/c5cef4bba4136d.html#f49)

Очищает все точки и сегменты.

<a id="entry-1d177721039c89"></a>

### `connect_points(id: int, to_id: int, bidirectional: bool = true) → void`

[a_star.cpp, строка 652](../source/core/c5cef4bba4136d.html#f44)

Создает сегмент между заданными точками. Если `bidirectional` равен `false`, разрешено только движение от `id` до `to_id`, но не в обратном направлении.



```gdscript
var astar = AStar2D.new()
astar.add_point(1, Vector2(1, 1))
astar.add_point(2, Vector2(0, 5))
astar.connect_points(1, 2, false)
```




```csharp
var astar = new AStar2D();
astar.AddPoint(1, new Vector2(1, 1));
astar.AddPoint(2, new Vector2(0, 5));
astar.ConnectPoints(1, 2, false);
```

<a id="entry-035fad2cb8bbe9"></a>

### `disconnect_points(id: int, to_id: int, bidirectional: bool = true) → void`

[a_star.cpp, строка 656](../source/core/c5cef4bba4136d.html#f45)

Удаляет сегмент между заданными точками. Если `bidirectional` равен `false`, предотвращается только движение от `id` до `to_id`, и возможно остается однонаправленный сегмент.

<a id="entry-9cdcdc901a6eda"></a>

### `get_available_point_id() → int`

[a_star.cpp, строка 595](../source/core/c5cef4bba4136d.html#f30)

Модификаторы `const`

Возвращает следующий доступный идентификатор точки без связанной с ним точки.

<a id="entry-bebc2e9ee72f23"></a>

### `get_closest_point(to_position: Vector2, include_disabled: bool = false) → int`

[a_star.cpp, строка 680](../source/core/c5cef4bba4136d.html#f51)

Модификаторы `const`

Возвращает идентификатор ближайшей точки к `to_position`, при необходимости принимая во внимание отключенные точки. Возвращает `-1`, если в пуле точек нет точек.
**Примечание:** Если несколько точек являются ближайшими к `to_position`, будет возвращена точка с наименьшим идентификатором, что гарантирует детерминированный результат.

<a id="entry-681fd5b84e9440"></a>

### `get_closest_position_in_segment(to_position: Vector2) → Vector2`

[a_star.cpp, строка 684](../source/core/c5cef4bba4136d.html#f52)

Модификаторы `const`

Возвращает ближайшую позицию к `to_position`, которая находится внутри сегмента между двумя соединенными точками.



```gdscript
var astar = AStar2D.new()
astar.add_point(1, Vector2(0, 0))
astar.add_point(2, Vector2(0, 5))
astar.connect_points(1, 2)
var res = astar.get_closest_position_in_segment(Vector2(3, 3)) # Returns (0, 3)
```




```csharp
var astar = new AStar2D();
astar.AddPoint(1, new Vector2(0, 0));
astar.AddPoint(2, new Vector2(0, 5));
astar.ConnectPoints(1, 2);
Vector2 res = astar.GetClosestPositionInSegment(new Vector2(3, 3)); // Returns (0, 3)
```



Результат находится в сегменте, который идет от `y = 0` до `y = 5`. Это ближайшая позиция в сегменте к заданной точке.

<a id="entry-4534c72ee2e892"></a>

### `get_id_path(from_id: int, to_id: int, allow_partial_path: bool = false) → PackedInt64Array`

[a_star.cpp, строка 771](../source/core/c5cef4bba4136d.html#f56)

Возвращает массив с идентификаторами точек, образующих путь, найденный AStar2D между заданными точками. Массив упорядочен от начальной точки до конечной точки пути.
Если параметр `from_id` point отключен, возвращает пустой массив (даже если `from_id == to_id`).
Если параметр `from_id` point не отключен, то нет допустимого пути к цели, и параметр `allow_partial_path` равен `true`, возвращает путь к ближайшей к цели точке, до которой можно добраться.
**Примечание:** Когда `allow_partial_path` равен `true` и параметр `to_id` отключен, поиск может занять необычно много времени.



```gdscript
var astar = AStar2D.new()
astar.add_point(1, Vector2(0, 0))
astar.add_point(2, Vector2(0, 1), 1) # Вес по умолчанию равен 1.
astar.add_point(3, Vector2(1, 1))
astar.add_point(4, Vector2(2, 0))

astar.connect_points(1, 2, false)
astar.connect_points(2, 3, false)
astar.connect_points(4, 3, false)
astar.connect_points(1, 4, false)

var res = astar.get_id_path(1, 3) # Возвращает [1, 2, 3]
```




```csharp
var astar = new AStar2D();
astar.AddPoint(1, new Vector2(0, 0));
astar.AddPoint(2, new Vector2(0, 1), 1); // Вес по умолчанию равен 1.
astar.AddPoint(3, new Vector2(1, 1));
astar.AddPoint(4, new Vector2(2, 0));

astar.ConnectPoints(1, 2, false);
astar.ConnectPoints(2, 3, false);
astar.ConnectPoints(4, 3, false);
astar.ConnectPoints(1, 4, false);
long[] res = astar.GetIdPath(1, 3); // Возвращает [1, 2, 3]
```



Если изменить вес второй точки на 3, то результатом будет `[1, 4, 3]`, потому что теперь, несмотря на большую длину пути, пройти через точку 4 «легче», чем через точку 2.

<a id="entry-36124981f2a90c"></a>

### `get_point_capacity() → int`

[a_star.cpp, строка 668](../source/core/c5cef4bba4136d.html#f48)

Модификаторы `const`

Возвращает емкость структуры, поддерживающей точки, полезно в сочетании с `reserve_space`.

<a id="entry-ea3a1698610b60"></a>

### `get_point_connections(id: int) → PackedInt64Array`

[a_star.cpp, строка 628](../source/core/c5cef4bba4136d.html#f38)

Возвращает массив с идентификаторами точек, образующих соединение с заданной точкой.



```gdscript
var astar = AStar2D.new()
astar.add_point(1, Vector2(0, 0))
astar.add_point(2, Vector2(0, 1))
astar.add_point(3, Vector2(1, 1))
astar.add_point(4, Vector2(2, 0))

astar.connect_points(1, 2, true)
astar.connect_points(1, 3, true)

var neighbors = astar.get_point_connections(1) # Returns [2, 3]
```




```csharp
var astar = new AStar2D();
astar.AddPoint(1, new Vector2(0, 0));
astar.AddPoint(2, new Vector2(0, 1));
astar.AddPoint(3, new Vector2(1, 1));
astar.AddPoint(4, new Vector2(2, 0));

astar.ConnectPoints(1, 2, true);
astar.ConnectPoints(1, 3, true);

long[] neighbors = astar.GetPointConnections(1); // Returns [2, 3]
```

<a id="entry-2343ebf51d6402"></a>

### `get_point_count() → int`

[a_star.cpp, строка 664](../source/core/c5cef4bba4136d.html#f47)

Модификаторы `const`

Возвращает текущее количество баллов в пуле баллов.

<a id="entry-361081c7296436"></a>

### `get_point_ids() → PackedInt64Array`

[a_star.cpp, строка 632](../source/core/c5cef4bba4136d.html#f39)

Возвращает массив всех идентификаторов точек.

<a id="entry-6187c97b471193"></a>

### `get_point_path(from_id: int, to_id: int, allow_partial_path: bool = false) → PackedVector2Array`

[a_star.cpp, строка 723](../source/core/c5cef4bba4136d.html#f55)

Возвращает массив точек, находящихся на пути, найденном AStar2D между заданными точками. Массив упорядочен от начальной точки до конечной точки пути.
Если параметр `from_id` point отключен, возвращает пустой массив (даже если `from_id == to_id`).
Если параметр `from_id` point не отключен, то нет допустимого пути к цели, и параметр `allow_partial_path` равен `true`, возвращает путь к точке, ближайшей к цели, до которой можно добраться.
**Примечание:** Этот метод не является потокобезопасным; его можно использовать только из одного потока одновременно. Рекомендуется использовать [Mutex](type-Mutex.md) для обеспечения эксклюзивного доступа к одному потоку во избежание состояний гонки.
Кроме того, когда `allow_partial_path` равен `true` и параметр `to_id` отключен, поиск может занять необычно много времени.

<a id="entry-3155c3fda0f7e0"></a>

### `get_point_position(id: int) → Vector2`

[a_star.cpp, строка 603](../source/core/c5cef4bba4136d.html#f32)

Модификаторы `const`

Возвращает положение точки, связанной с указанным `id`.

<a id="entry-99ec387ca6f7cf"></a>

### `get_point_weight_scale(id: int) → float`

[a_star.cpp, строка 612](../source/core/c5cef4bba4136d.html#f34)

Модификаторы `const`

Возвращает весовую шкалу точки, связанной с указанным `id`.

<a id="entry-27a766dc245ff5"></a>

### `has_point(id: int) → bool`

[a_star.cpp, строка 624](../source/core/c5cef4bba4136d.html#f37)

Модификаторы `const`

Возвращает, существует ли точка, связанная с указанным `id`.

<a id="entry-a80a9cd21c0311"></a>

### `is_point_disabled(id: int) → bool`

[a_star.cpp, строка 648](../source/core/c5cef4bba4136d.html#f43)

Модификаторы `const`

Возвращает, отключена ли точка для поиска пути. По умолчанию все точки включены.

<a id="entry-7973079fe3772f"></a>

### `remove_point(id: int) → void`

[a_star.cpp, строка 620](../source/core/c5cef4bba4136d.html#f36)

Удаляет точку, связанную с указанным `id`, из пула точек.

<a id="entry-3075c118a847d3"></a>

### `reserve_space(num_nodes: int) → void`

[a_star.cpp, строка 676](../source/core/c5cef4bba4136d.html#f50)

Резервирует внутреннее пространство для точек `num_nodes`. Полезно, если вы добавляете известное большое количество точек одновременно, например, точек на сетке.

<a id="entry-b272a5cbd0a6da"></a>

### `set_point_disabled(id: int, disabled: bool = true) → void`

[a_star.cpp, строка 644](../source/core/c5cef4bba4136d.html#f42)

Отключает или включает указанную точку для поиска пути. Полезно для создания временного препятствия.

<a id="entry-181e9883127f4e"></a>

### `set_point_position(id: int, position: Vector2) → void`

[a_star.cpp, строка 608](../source/core/c5cef4bba4136d.html#f33)

Устанавливает `position` для точки с указанным `id`.

<a id="entry-5386250bd49a3c"></a>

### `set_point_weight_scale(id: int, weight_scale: float) → void`

[a_star.cpp, строка 616](../source/core/c5cef4bba4136d.html#f35)

Устанавливает `weight_scale` для точки с заданным `id`. `weight_scale` умножается на результат `_compute_cost` при определении общей стоимости перемещения по сегменту от соседней точки до этой точки.

## Свойства

<a id="entry-f39e96905f077c"></a>

### `neighbor_filter_enabled`

Тип `bool` · Запись `set_neighbor_filter_enabled` · Чтение `is_neighbor_filter_enabled` · По умолчанию `false`

Если `true`, то включается фильтрация соседей через `_filter_neighbor`.

## Дополнительные методы в дампе Windows

<a id="entry-f83464102b758c"></a>

### `set_neighbor_filter_enabled(enabled: bool) → void`

[a_star.cpp, строка 640](../source/core/c5cef4bba4136d.html#f41)

Записывает значение свойства `neighbor_filter_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-008c655b4af9fb"></a>

### `is_neighbor_filter_enabled() → bool`

[a_star.cpp, строка 636](../source/core/c5cef4bba4136d.html#f40)

Возвращает значение свойства `neighbor_filter_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/math/a_star.compat.inc](../source/core/61dd6ed35f5558.html)
- [core/math/a_star.cpp](../source/core/c5cef4bba4136d.html)
