# AStarGrid2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AStarGrid2D.xml)

Реализация A* для поиска кратчайшего пути между двумя точками на частичной двумерной сетке.

[AStarGrid2D](type-AStarGrid2D.md) — это вариант [AStar2D](type-AStar2D.md), который специализирован для частичных 2D-сеток. Он проще в использовании, поскольку не требует ручного создания точек и их соединения. Этот класс также поддерживает несколько типов эвристик, режимы для диагонального перемещения и режим прыжка для ускорения вычислений.
Чтобы использовать [AStarGrid2D](type-AStarGrid2D.md), вам нужно только задать `region` сетки, опционально задать `cell_size`, а затем вызвать метод `update`:



```gdscript
var astar_grid = AStarGrid2D.new()
astar_grid.region = Rect2i(0, 0, 32, 32)
astar_grid.cell_size = Vector2(16, 16)
astar_grid.update()
print(astar_grid.get_id_path(Vector2i(0, 0), Vector2i(3, 4))) # Prints [(0, 0), (1, 1), (2, 2), (3, 3), (3, 4)]
print(astar_grid.get_point_path(Vector2i(0, 0), Vector2i(3, 4))) # Prints [(0, 0), (16, 16), (32, 32), (48, 48), (48, 64)]
```




```csharp
AStarGrid2D astarGrid = new AStarGrid2D();
astarGrid.Region = new Rect2I(0, 0, 32, 32);
astarGrid.CellSize = new Vector2I(16, 16);
astarGrid.Update();
GD.Print(astarGrid.GetIdPath(Vector2I.Zero, new Vector2I(3, 4))); // Prints [(0, 0), (1, 1), (2, 2), (3, 3), (3, 4)]
GD.Print(astarGrid.GetPointPath(Vector2I.Zero, new Vector2I(3, 4))); // Prints [(0, 0), (16, 16), (32, 32), (48, 48), (48, 64)]
```



Чтобы удалить точку из сетки поиска пути, ее необходимо сделать «сплошной» с помощью `set_point_solid`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Grid-based Navigation with AStarGrid2D Demo](https://godotengine.org/asset-library/asset/2723)

## Методы

<a id="entry-8b9100eadf37e4"></a>

### `_compute_cost(from_id: Vector2i, to_id: Vector2i) → float`

[a_star_grid_2d.cpp, строка 595](../source/core/303711c2fdd1ca.html#f37)

Модификаторы `virtual const`

Вызывается при вычислении стоимости между двумя соединенными точками.
Обратите внимание, что эта функция скрыта по умолчанию в классе [AStarGrid2D](type-AStarGrid2D.md).

<a id="entry-35fd67fcd552b0"></a>

### `_estimate_cost(from_id: Vector2i, end_id: Vector2i) → float`

[a_star_grid_2d.cpp, строка 587](../source/core/303711c2fdd1ca.html#f36)

Модификаторы `virtual const`

Вызывается при оценке стоимости между точкой и конечной точкой пути.
Обратите внимание, что эта функция скрыта по умолчанию в классе [AStarGrid2D](type-AStarGrid2D.md).

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[a_star_grid_2d.cpp, строка 603](../source/core/303711c2fdd1ca.html#f38)

Очищает сетку и устанавливает `region` на `Rect2i(0, 0, 0, 0)`.

<a id="entry-5b673f99b5a701"></a>

### `fill_solid_region(region: Rect2i, solid: bool = true) → void`

[a_star_grid_2d.cpp, строка 244](../source/core/303711c2fdd1ca.html#f30)

Заполняет указанную `region` на сетке указанным значением для флага сплошной заливки.
**Примечание:** Вызов `update` не требуется после вызова этой функции.

<a id="entry-290d33f84c4cdc"></a>

### `fill_weight_scale_region(region: Rect2i, weight_scale: float) → void`

[a_star_grid_2d.cpp, строка 258](../source/core/303711c2fdd1ca.html#f31)

Заполняет указанную `region` на сетке указанным значением для весовой шкалы.
**Примечание:** Вызов `update` не требуется после вызова этой функции.

<a id="entry-6829fe5f620066"></a>

### `get_id_path(from_id: Vector2i, to_id: Vector2i, allow_partial_path: bool = false) → Vector2i[]`

[a_star_grid_2d.cpp, строка 685](../source/core/303711c2fdd1ca.html#f42)

Возвращает массив с идентификаторами точек, образующих путь, найденный AStar2D между заданными точками. Массив упорядочен от начальной точки до конечной точки пути.
Если параметр `from_id` point отключен, возвращает пустой массив (даже если `from_id == to_id`).
Если параметр `from_id` point не отключен, то нет допустимого пути к цели, и `allow_partial_path` имеет значение `true`, возвращает путь к ближайшей к цели точке, до которой можно добраться.
**Примечание:** Когда `allow_partial_path` имеет значение `true` и `to_id` имеет значение solid, поиск может занять необычно много времени.

<a id="entry-272f6066cd3fda"></a>

### `get_point_data_in_region(region: Rect2i) → Dictionary[]`

[a_star_grid_2d.cpp, строка 614](../source/core/303711c2fdd1ca.html#f40)

Модификаторы `const`

Возвращает массив словарей с данными точек (`id`: [Vector2i](type-Vector2i.md), `position`: [Vector2](type-Vector2.md), `solid`: [bool](type-bool.md), `weight_scale`: [float](type-float.md)) в области [param].

<a id="entry-77e26c3c723dd9"></a>

### `get_point_path(from_id: Vector2i, to_id: Vector2i, allow_partial_path: bool = false) → PackedVector2Array`

[a_star_grid_2d.cpp, строка 641](../source/core/303711c2fdd1ca.html#f41)

Возвращает массив точек, находящихся на пути, найденном с помощью [AStarGrid2D](type-AStarGrid2D.md) между заданными точками. Массив упорядочен от начальной точки до конечной точки пути.
Если `from_id` point отключено, возвращает пустой массив (даже если `from_id == to_id`).
Если `from_id` point не отключено, то нет допустимого пути к цели, и `allow_partial_path` равно `true`, возвращает путь к точке, ближайшей к цели, до которой можно добраться.
**Примечание:** Этот метод не является потокобезопасным; его можно использовать только из одного потока одновременно. Рекомендуется использовать [Mutex](type-Mutex.md) для обеспечения эксклюзивного доступа к одному потоку во избежание состояний гонки.
Кроме того, когда `allow_partial_path` равно `true` и `to_id` равно solid, поиск может занять необычно много времени.

<a id="entry-ec76521324fdf6"></a>

### `get_point_position(id: Vector2i) → Vector2`

[a_star_grid_2d.cpp, строка 608](../source/core/303711c2fdd1ca.html#f39)

Модификаторы `const`

Возвращает положение точки, связанной с указанным `id`.

<a id="entry-84a30ebe52f427"></a>

### `get_point_weight_scale(id: Vector2i) → float`

[a_star_grid_2d.cpp, строка 238](../source/core/303711c2fdd1ca.html#f29)

Модификаторы `const`

Возвращает весовую шкалу точки, связанной с указанным `id`.

<a id="entry-895b3ad5138c8d"></a>

### `is_dirty() → bool`

[a_star_grid_2d.cpp, строка 180](../source/core/303711c2fdd1ca.html#f17)

Модификаторы `const`

Указывает, что параметры сетки были изменены и необходимо вызвать `update`.

<a id="entry-28f2a19653339a"></a>

### `is_in_bounds(x: int, y: int) → bool`

[a_star_grid_2d.cpp, строка 172](../source/core/303711c2fdd1ca.html#f15)

Модификаторы `const`

Возвращает `true`, если `x` и `y` являются допустимой координатой сетки (id), т. е. если она находится внутри `region`. Эквивалентно `region.has_point(Vector2i(x, y))`.

<a id="entry-1599bf70fecc52"></a>

### `is_in_boundsv(id: Vector2i) → bool`

[a_star_grid_2d.cpp, строка 176](../source/core/303711c2fdd1ca.html#f16)

Модификаторы `const`

Возвращает `true`, если вектор `id` является допустимой координатой сетки, т. е. если он находится внутри `region`. Эквивалентно `region.has_point(id)`.

<a id="entry-fe7029a7c379a4"></a>

### `is_point_solid(id: Vector2i) → bool`

[a_star_grid_2d.cpp, строка 225](../source/core/303711c2fdd1ca.html#f27)

Модификаторы `const`

Возвращает `true`, если точка отключена для поиска пути. По умолчанию все точки включены.

<a id="entry-4d028a60058cdf"></a>

### `set_point_solid(id: Vector2i, solid: bool = true) → void`

[a_star_grid_2d.cpp, строка 219](../source/core/303711c2fdd1ca.html#f26)

Отключает или включает указанную точку для поиска пути. Полезно для создания препятствия. По умолчанию включены все точки.
**Примечание:** Вызов `update` не требуется после вызова этой функции.

<a id="entry-28748c77275825"></a>

### `set_point_weight_scale(id: Vector2i, weight_scale: float) → void`

[a_star_grid_2d.cpp, строка 231](../source/core/303711c2fdd1ca.html#f28)

Устанавливает `weight_scale` для точки с заданным `id`. `weight_scale` умножается на результат `_compute_cost` при определении общей стоимости перемещения по сегменту от соседней точки до этой точки.
**Примечание:** Вызов `update` не требуется после вызова этой функции.

<a id="entry-1e82b860134b73"></a>

### `update() → void`

[a_star_grid_2d.cpp, строка 125](../source/core/303711c2fdd1ca.html#f14)

Обновляет внутреннее состояние сетки в соответствии с параметрами, чтобы подготовить ее к поиску пути. Необходимо вызывать, если параметры, такие как `region`, `cell_size` или `offset`, изменены. `is_dirty` вернет `true`, если это так и это необходимо вызвать.
**Примечание:** Все данные точек (твердость и шкала веса) будут очищены.

## Свойства

<a id="entry-a13fb54d49c682"></a>

### `cell_shape`

Тип `int` · Запись `set_cell_shape` · Чтение `get_cell_shape` · Перечисление `AStarGrid2D.CellShape` · По умолчанию `0`

Форма ячейки. Влияет на то, как позиции размещаются в сетке. Если изменено, необходимо вызвать `update` перед поиском следующего пути.

<a id="entry-612749fadbd38d"></a>

### `cell_size`

Тип `Vector2` · Запись `set_cell_size` · Чтение `get_cell_size` · По умолчанию `Vector2(1, 1)`

Размер ячейки точки, который будет применен для расчета результирующей позиции точки, возвращаемой `get_point_path`. Если изменено, `update` необходимо вызвать перед поиском следующего пути.

<a id="entry-fb9e9fc6aebd91"></a>

### `default_compute_heuristic`

Тип `int` · Запись `set_default_compute_heuristic` · Чтение `get_default_compute_heuristic` · Перечисление `AStarGrid2D.Heuristic` · По умолчанию `0`

Значение по умолчанию `Heuristic`, которое будет использоваться для расчета стоимости между двумя точками, если `_compute_cost` не был переопределен.

<a id="entry-ae5594976993b4"></a>

### `default_estimate_heuristic`

Тип `int` · Запись `set_default_estimate_heuristic` · Чтение `get_default_estimate_heuristic` · Перечисление `AStarGrid2D.Heuristic` · По умолчанию `0`

Значение по умолчанию `Heuristic`, которое будет использоваться для расчета стоимости между точкой и конечной точкой, если `_estimate_cost` не был переопределен.

<a id="entry-f434dd04bb8c2a"></a>

### `diagonal_mode`

Тип `int` · Запись `set_diagonal_mode` · Чтение `get_diagonal_mode` · Перечисление `AStarGrid2D.DiagonalMode` · По умолчанию `0`

Конкретный режим `DiagonalMode`, который заставит путь избегать или принимать указанные диагонали.

<a id="entry-9bdab0db60fbd9"></a>

### `jumping_enabled`

Тип `bool` · Запись `set_jumping_enabled` · Чтение `is_jumping_enabled` · По умолчанию `false`

Включает или отключает возможность перехода через промежуточные точки и ускоряет алгоритм поиска.
**Примечание:** В настоящее время включение отключает учет масштабирования веса при поиске пути.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение сетки, которое будет применено для расчета результирующего положения точки, возвращаемого `get_point_path`. Если изменено, `update` необходимо вызвать перед поиском следующего пути.

<a id="entry-1c3bd0bf21143f"></a>

### `region`

Тип `Rect2i` · Запись `set_region` · Чтение `get_region` · По умолчанию `Rect2i(0, 0, 0, 0)`

Область ячеек сетки, доступная для поиска пути. Если изменено, необходимо вызвать `update` перед поиском следующего пути.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2i(0, 0)`

Размер сетки (количество ячеек размером `cell_size` на каждой оси). Если изменено, необходимо вызвать `update` перед поиском следующего пути.

**deprecated** Вместо этого используйте `region`.

## Константы и перечисления

<a id="entry-b1c197b513f705"></a>

### `HEURISTIC_EUCLIDEAN`

Значение `0` · Перечисление `Heuristic`

[Евклидова эвристика (Euclidean heuristic) ](https://en.wikipedia.org/wiki/Euclidean_distance), используемая для поиска пути, по следующей формуле:


```
dx = abs(to_id.x - from_id.x)
dy = abs(to_id.y - from_id.y)
result = sqrt(dx * dx + dy * dy)
```


**Примечание:** Это также внутренняя эвристика, используемая в [AStar3D](type-AStar3D.md) и [AStar2D](type-AStar2D.md) по умолчанию (с включением возможной координаты оси z).

<a id="entry-60da9ffb1e007a"></a>

### `HEURISTIC_MANHATTAN`

Значение `1` · Перечисление `Heuristic`

[Manhattan heuristic](https://en.wikipedia.org/wiki/Taxicab_geometry) для использования при поиске пути с использованием следующей формулы:


```
dx = abs(to_id.x - from_id.x)
dy = abs(to_id.y - from_id.y)
result = dx + dy
```


**Примечание:** Эта эвристика предназначена для использования с 4-сторонними ортогональными движениями, обеспечиваемыми установкой `diagonal_mode` на `DIAGONAL_MODE_NEVER`.

<a id="entry-cd4da630b9beab"></a>

### `HEURISTIC_OCTILE`

Значение `2` · Перечисление `Heuristic`

Эвристика Octile, используемая для поиска пути, использует следующую формулу:


```
dx = abs(to_id.x - from_id.x)
dy = abs(to_id.y - from_id.y)
f = sqrt(2) - 1
result = (dx < dy) ? f * dx + dy : f * dy + dx;
```

<a id="entry-107551ea421943"></a>

### `HEURISTIC_CHEBYSHEV`

Значение `3` · Перечисление `Heuristic`

[Chebyshev heuristic](https://en.wikipedia.org/wiki/Chebyshev_distance) для использования при поиске пути с использованием следующей формулы:


```
dx = abs(to_id.x - from_id.x)
dy = abs(to_id.y - from_id.y)
result = max(dx, dy)
```

<a id="entry-c972d4230af2ac"></a>

### `HEURISTIC_MAX`

Значение `4` · Перечисление `Heuristic`

Представляет размер перечисления `Heuristic`.

<a id="entry-24a99d554b2758"></a>

### `DIAGONAL_MODE_ALWAYS`

Значение `0` · Перечисление `DiagonalMode`

Алгоритм поиска пути будет игнорировать сплошных соседей вокруг целевой ячейки и разрешать проход по диагоналям.

<a id="entry-5982c6e855e5d2"></a>

### `DIAGONAL_MODE_NEVER`

Значение `1` · Перечисление `DiagonalMode`

Алгоритм поиска пути будет игнорировать все диагонали, и путь всегда будет ортогональным.

<a id="entry-b63f9422926442"></a>

### `DIAGONAL_MODE_AT_LEAST_ONE_WALKABLE`

Значение `2` · Перечисление `DiagonalMode`

Алгоритм поиска пути избегает использования диагоналей, если вокруг соседних ячеек определенного сегмента пути размещено не менее двух препятствий.

<a id="entry-0e36c0c500da18"></a>

### `DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES`

Значение `3` · Перечисление `DiagonalMode`

Алгоритм поиска пути избегает использования диагоналей, если вокруг соседних ячеек определенного сегмента пути размещено какое-либо препятствие.

<a id="entry-a223a0d81a608c"></a>

### `DIAGONAL_MODE_MAX`

Значение `4` · Перечисление `DiagonalMode`

Представляет размер перечисления `DiagonalMode`.

<a id="entry-eac80abc8e19ca"></a>

### `CELL_SHAPE_SQUARE`

Значение `0` · Перечисление `CellShape`

Прямоугольная форма ячеек.

<a id="entry-d491002a80d0b2"></a>

### `CELL_SHAPE_ISOMETRIC_RIGHT`

Значение `1` · Перечисление `CellShape`

Форма ячейки ромба (для изометрического вида). Координаты ячейки, где горизонтальная ось идет вверх-вправо, а вертикальная — вниз-вправо.

<a id="entry-1724d6a0a789ad"></a>

### `CELL_SHAPE_ISOMETRIC_DOWN`

Значение `2` · Перечисление `CellShape`

Форма ячейки ромба (для изометрического вида). Координаты ячейки, где горизонтальная ось идет вниз-вправо, а вертикальная — вниз-влево.

<a id="entry-dbeac1dac6f14b"></a>

### `CELL_SHAPE_MAX`

Значение `3` · Перечисление `CellShape`

Представляет размер перечисления `CellShape`.

## Дополнительные методы в дампе Windows

<a id="entry-40f02ef2c3871d"></a>

### `set_region(region: Rect2i) → void`

[a_star_grid_2d.cpp, строка 64](../source/core/303711c2fdd1ca.html#f4)

Записывает значение свойства `region`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d5568099cd4f2b"></a>

### `get_region() → Rect2i`

[a_star_grid_2d.cpp, строка 72](../source/core/303711c2fdd1ca.html#f5)

Возвращает значение свойства `region`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-711be3c344d5c7"></a>

### `set_size(size: Vector2i) → void`

[a_star_grid_2d.cpp, строка 76](../source/core/303711c2fdd1ca.html#f6)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-99ef2bd0fa3bb0"></a>

### `get_size() → Vector2i`

[a_star_grid_2d.cpp, строка 85](../source/core/303711c2fdd1ca.html#f7)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[a_star_grid_2d.cpp, строка 89](../source/core/303711c2fdd1ca.html#f8)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[a_star_grid_2d.cpp, строка 96](../source/core/303711c2fdd1ca.html#f9)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7c4518b5f93663"></a>

### `set_cell_size(cell_size: Vector2) → void`

[a_star_grid_2d.cpp, строка 100](../source/core/303711c2fdd1ca.html#f10)

Записывает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00a9f37e25bf3d"></a>

### `get_cell_size() → Vector2`

[a_star_grid_2d.cpp, строка 107](../source/core/303711c2fdd1ca.html#f11)

Возвращает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c6852b181665f2"></a>

### `set_cell_shape(cell_shape: enum::AStarGrid2D.CellShape) → void`

[a_star_grid_2d.cpp, строка 111](../source/core/303711c2fdd1ca.html#f12)

Записывает значение свойства `cell_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-72a43d1e981341"></a>

### `get_cell_shape() → enum::AStarGrid2D.CellShape`

[a_star_grid_2d.cpp, строка 121](../source/core/303711c2fdd1ca.html#f13)

Возвращает значение свойства `cell_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1d06bcfeaf80d"></a>

### `set_jumping_enabled(enabled: bool) → void`

[a_star_grid_2d.cpp, строка 184](../source/core/303711c2fdd1ca.html#f18)

Записывает значение свойства `jumping_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e87ef55dde98c"></a>

### `is_jumping_enabled() → bool`

[a_star_grid_2d.cpp, строка 188](../source/core/303711c2fdd1ca.html#f19)

Возвращает значение свойства `jumping_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9894d67701aba0"></a>

### `set_diagonal_mode(mode: enum::AStarGrid2D.DiagonalMode) → void`

[a_star_grid_2d.cpp, строка 192](../source/core/303711c2fdd1ca.html#f20)

Записывает значение свойства `diagonal_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c3dee1e48e7bf"></a>

### `get_diagonal_mode() → enum::AStarGrid2D.DiagonalMode`

[a_star_grid_2d.cpp, строка 197](../source/core/303711c2fdd1ca.html#f21)

Возвращает значение свойства `diagonal_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-58b489cdc8bcdb"></a>

### `set_default_compute_heuristic(heuristic: enum::AStarGrid2D.Heuristic) → void`

[a_star_grid_2d.cpp, строка 201](../source/core/303711c2fdd1ca.html#f22)

Записывает значение свойства `default_compute_heuristic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26c23a073c7aeb"></a>

### `get_default_compute_heuristic() → enum::AStarGrid2D.Heuristic`

[a_star_grid_2d.cpp, строка 206](../source/core/303711c2fdd1ca.html#f23)

Возвращает значение свойства `default_compute_heuristic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-56822fafd8b382"></a>

### `set_default_estimate_heuristic(heuristic: enum::AStarGrid2D.Heuristic) → void`

[a_star_grid_2d.cpp, строка 210](../source/core/303711c2fdd1ca.html#f24)

Записывает значение свойства `default_estimate_heuristic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb2ea96e517843"></a>

### `get_default_estimate_heuristic() → enum::AStarGrid2D.Heuristic`

[a_star_grid_2d.cpp, строка 215](../source/core/303711c2fdd1ca.html#f25)

Возвращает значение свойства `default_estimate_heuristic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/math/a_star_grid_2d.compat.inc](../source/core/3444ddabfc4db5.html)
- [core/math/a_star_grid_2d.cpp](../source/core/303711c2fdd1ca.html)
- [core/math/a_star_grid_2d.h](../source/core/663e8166b0f496.html)
