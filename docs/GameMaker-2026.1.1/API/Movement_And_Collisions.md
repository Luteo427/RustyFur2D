# Movement And Collisions

[Алфавитный указатель](../Функции.md)

## collision_circle

`collision_circle(x1, y1, rad, obj, prec, notme)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет круглую зону вокруг точки столкновения с указанным(и) объектом(ями), объектные образцы данного объекта и/или картонные плитки и возвращает первый найденный результат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x центра круга для проверки. |
| `y1` | `Real` | Обязательный | Координаты y центра круга проверяются. |
| `rad` | `Real` | Обязательный | Радиус (расстояние в пикселях от центра до края). |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Основана ли проверка на столкновениях между пикселем и идеальным действием (true = медленно) или на его граничном ящике в целом (false = быстро). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |

Подсказка имён компилятора — `collision_circle(x1,y1,radius,obj,prec,notme)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a circular zone around a point for a collision with the given instance(s), instances of the given object and/or tile maps, and returns the first result found.

`x1` — The x coordinate of the center of the circle to check.

`y1` — The y coordinate of the center of the circle to check.

`rad` — The radius (distance in pixels from its center to its edge).

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on pixel-perfect collisions (true = slow) or its bounding box in general (false = fast).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

</details>

**Особенности применения**

- Эта проверка может быть либо точной, либо нет, но для точного включения столкновения объект или экземпляр объекта, который вы проверяете, также должен иметь точные столкновения, предусмотренные для их спрайтного изображения.
- Пример круга коллизий Здесь, пример объекта в середине использует окружность столкновения для проверки на случай объектов шарового объекта.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-f88a1b55f92e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle.htm)

## collision_circle_list

`collision_circle_list(x1, y1, rad, obj, prec, notme, list, ordered)` → `Real`

**Статус** — Pure=`false`.

Эта функция проверяет круглую зону вокруг точки столкновения с указанным(и) объектом(ями), объектные примеры данного объекта и/или картонные плитки. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x центра круга для проверки. |
| `y1` | `Real` | Обязательный | Координаты y центра круга проверяются. |
| `rad` | `Real` | Обязательный | Радиус (расстояние в пикселях от центра до края). |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

Подсказка имён компилятора — `collision_circle_list(x1,y1,radius,obj,prec,notme,list,ordered)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a circular zone around a point for a collision with the given instance(s), instances of the given object and/or tile maps. It returns the number of results found and adds them to the given DS list.

`x1` — The x coordinate of the center of the circle to check.

`y1` — The y coordinate of the center of the circle to check.

`rad` — The radius (distance in pixels from its center to its edge).

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Эта функция аналогична функции collision_circle, только вместо того, чтобы обнаруживать один экземпляр объекта/карту плитки при столкновении, она обнаруживает несколько вариантов объекта или картонные карты.
- Вы также представляете список DS, так что значения идентификатора любого объекта (или картотек), вступающего в коллекцию вызова объекта, будут добавлены в конец данного списка.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-d3f6cfad9cc5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_circle_list.htm)

## collision_ellipse

`collision_ellipse(x1, y1, x2, y2, obj, prec, notme)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет эллиптический район вокруг точки столкновения с данным(и) объектом(ами), объектными образцами данного объекта и/или картонными плитками и возвращает первый найденный результат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x левой стороны эллипса проверяются. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны эллипса, чтобы проверить. |
| `x2` | `Real` | Обязательный | Координаты x правой стороны эллипса для проверки. |
| `y2` | `Real` | Обязательный | Координаты y нижней стороны эллипса для проверки. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks an elliptical zone around a point for a collision with the given instance(s), instances of the given object and/or tile maps, and returns the first result found.

`x1` — The x coordinate of the left side of the ellipse to check.

`y1` — The y coordinate of the top side of the ellipse to check.

`x2` — The x coordinate of the right side of the ellipse to check.

`y2` — The y coordinate of the bottom side of the ellipse to check.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

</details>

**Особенности применения**

- Это столкновение может быть проверено как точное или нет, и вы также можете сделать выбор в отношении случая объекта, запускающего сам код или нет.
- Пример коллизий эллипса Здесь, пример объекта в середине использует эллипс для проверки на предмет локаций объекта шарового объекта.
- Этот код проверяет эллиптическая зона в пределах 50x, 50y и 200x, 100y на объекте obj_player.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-d859960f8a52) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse.htm)

## collision_ellipse_list

`collision_ellipse_list(x1, y1, x2, y2, obj, prec, notme, list, ordered)` → `Real`

**Статус** — Pure=`false`.

Эта функция проверяет эллиптическая зона вокруг точки для столкновения с данной(ыми) случай(ами) объекта(ов), объектные примеры данного объекта и/или картонные плитки. Она возвращает количество найденных результатов и добавляет их к данному списку DS. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x левой стороны эллипса проверяются. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны эллипса, чтобы проверить. |
| `x2` | `Real` | Обязательный | Координаты x правой стороны эллипса для проверки. |
| `y2` | `Real` | Обязательный | Координаты y нижней стороны эллипса для проверки. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks an elliptical zone around a point for a collision with the given instance(s), instances of the given object and/or tile maps. It returns the number of results found and adds them to the given DS list. It returns the number of results found and adds them to the given DS list.

`x1` — The x coordinate of the left side of the ellipse to check.

`y1` — The y coordinate of the top side of the ellipse to check.

`x2` — The x coordinate of the right side of the ellipse to check.

`y2` — The y coordinate of the bottom side of the ellipse to check.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Эта функция аналогична функции collision_ellipse, только вместо того, чтобы обнаруживать один экземпляр объекта/карту плитки при столкновении, она обнаруживает несколько вариантов объекта или картонные карты.
- Вы также представляете список DS, так что значения идентификатора любого объекта (или картотек), вступающего в коллекцию вызова объекта, будут добавлены в конец данного списка.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-ed08265217ec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_ellipse_list.htm)

## collision_line

`collision_line(x1, y1, x2, y2, obj, prec, notme)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет вдоль линии на столкновение с указанным(и) объектом(ями), объективом и/или картонной плиткой и возвращает первый найденный результат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks along a line for a collision with the given instance(s), instances of the given object and/or tile maps, and returns the first result found.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

</details>

**Особенности применения**

- Эта проверка может быть либо точной, либо нет, но для точного включения столкновения объект или экземпляр объекта, который вы проверяете, также должен иметь точные столкновения, предусмотренные для их спрайтного изображения.
- Пример линии столкновения Помните, что для точного учета столкновений как изображение объекта, так и функция столкновения должны иметь точную маркировку, как указано на нем.
- Этот код получает все примеры объектов obj_enemy для проверки вдоль линии от 100x, 400y до 100x, 600y на столкновение с собой, и если есть один, то они уничтожены.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-2e5bc2cddd9a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line.htm)

## collision_line_list

`collision_line_list(x1, y1, x2, y2, obj, prec, notme, list, ordered)` → `Real`

**Статус** — Pure=`false`.

Эта функция проверяет вдоль линии на столкновение с указанным(и) объектом(ями), предметными образцами данного объекта и/или картонными плитками. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks along a line for a collision with the given instance(s), instances of the given object and/or tile maps. It returns the number of results found and adds them to the given DS list.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Эта функция аналогична функции collision_line, только вместо того, чтобы обнаруживать один экземпляр объекта/карту плитки при столкновении, она обнаруживает несколько вариантов объекта/карты плитки.
- Вы также представляете список DS, так что идентификаторы любого объекта (или картонные карты), вступающего в коллекцию вызова объекта, будут добавлены в конец данного списка.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-cc7962950d0f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_line_list.htm)

## collision_point

`collision_point(x, y, obj, prec, notme)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет точку для столкновения с данным(и) объектом(ами), предметными образцами данного объекта и/или картонными плитками и возвращает первый найденный результат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x точки для проверки. |
| `y` | `Real` | Обязательный | Координаты точки y проверяются. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a point for a collision with the given instance(s), instances of the given object and/or tile maps, and returns the first result found.

`x` — The x coordinate of the point to check.

`y` — The y coordinate of the point to check.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

</details>

**Особенности применения**

- Эта проверка может быть либо точной, либо нет, но для точного включения столкновения объект или экземпляр объекта, который вы проверяете, также должен иметь точные столкновения, предусмотренные для их спрайтного изображения.
- Не забывайте, что для точного учета столкновений как изображение объекта, так и функция столкновения должны иметь точную маркировку, как указано на нем.
- Здесь мы проверяем точку в положении объекта, выполняющего код для столкновений с объектом, на примере объекта obj_cursor.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-29be19976595) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point.htm)

## collision_point_list

`collision_point_list(x, y, obj, prec, notme, list, ordered)` → `Real`

**Статус** — Pure=`false`.

Эта функция проверяет точку для столкновения с указанным(и) объектом(ами), объектными примерами данного объекта и/или картонными плитками. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x точки для проверки. |
| `y` | `Real` | Обязательный | Координаты точки y проверяются. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a point for a collision with the given instance(s), instances of the given object and/or tile maps. It returns the number of results found and adds them to the given DS list.

`x` — The x coordinate of the point to check.

`y` — The y coordinate of the point to check.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Эта функция аналогична функции collision_point, только вместо того, чтобы обнаруживать один экземпляр объекта/карту плитки при столкновении, она обнаруживает несколько вариантов объекта/карты плитки.
- Вы подаете x/y положение точки для проверки и вы можете установить проверку точно (в этом случае все проверяемые объекты должны иметь точные противоударные маски) и будет ли проверка включать запрос объекта вызова или нет.
- Вы также представляете список DS, так что значения идентификатора любого объекта (или картотек), вступающего в коллекцию вызова объекта, будут добавлены в конец данного списка.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-9ab2b6a91c6c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_point_list.htm)

## collision_rectangle

`collision_rectangle(x1, y1, x2, y2, obj, prec, notme)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция проверяет прямоугольную зону на столкновение с указанным(и) объектом(ями), объектные образцы данного объекта и/или картонные плитки и возвращает первый найденный результат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Для проверки координаты x левой стороны прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны прямоугольника для проверки. |
| `x2` | `Real` | Обязательный | Для проверки координаты x правой стороны прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней стороны прямоугольника для проверки. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a rectangular area for a collision with the given instance(s), instances of the given object and/or tile maps, and returns the first result found.

`x1` — The x coordinate of the left side of the rectangle to check.

`y1` — The y coordinate of the top side of the rectangle to check.

`x2` — The x coordinate of the right side of the rectangle to check.

`y2` — The y coordinate of the bottom side of the rectangle to check.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

</details>

**Особенности применения**

- Это столкновение может быть проверено как точное или нет, и вы также можете сделать выбор в отношении случая объекта, запускающего сам код или нет.
- В этом случае объект в центре использует ударный прямоугольник для проверки образцов объекта шарового объекта.
- Этот короткий код использует collision_rectangle для проверки площади в комнате от 50x, 50y (слева от прямоугольника) до 200x, 200y (справа внизу от прямоугольника) на предметный образец объекта под названием obj_ball.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-826cad579469) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle.htm)

## collision_rectangle_list

`collision_rectangle_list(x1, y1, x2, y2, obj, prec, notme, list, ordered)` → `Real`

**Статус** — Pure=`false`.

Эта функция проверяет прямоугольную зону на столкновение с указанным(и) объектом(ами), объектные примеры данного объекта и/или картонные плитки. Она возвращает количество найденных результатов и добавляет их к данному списку DS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Для проверки координаты x левой стороны прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны прямоугольника для проверки. |
| `x2` | `Real` | Обязательный | Для проверки координаты x правой стороны прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней стороны прямоугольника для проверки. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Constant.Other,Array` | Обязательный | Объект для проверки на столкновение объекта. |
| `prec` | `Bool` | Обязательный | Была ли проверка основана на точных столкновениях (true, т.е. медленнее) или на его граничном ящике в целом (false, быстрее). |
| `notme` | `Bool` | Обязательный | Следует ли исключать случай вызова объекта, если это уместно (true), или нет (false). |
| `list` | `Id.DsList` | Обязательный | Список DS, используемый для хранения идентификаторов коллизий объектов. |
| `ordered` | `Bool` | Обязательный | Следует ли заказывать список по расстоянию (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a rectangular area for a collision with the given instance(s), instances of the given object and/or tile maps. It returns the number of results found and adds them to the given DS list.

`x1` — The x coordinate of the left side of the rectangle to check.

`y1` — The y coordinate of the top side of the rectangle to check.

`x2` — The x coordinate of the right side of the rectangle to check.

`y2` — The y coordinate of the bottom side of the rectangle to check.

`obj` — The object to check for instance collisions.

`prec` — Whether the check is based on precise collisions (true, which is slower) or its bounding box in general (false, faster).

`notme` — Whether the calling instance, if relevant, should be excluded (true) or not (false).

`list` — The DS list to use to store the IDs of colliding instances.

`ordered` — Whether the list should be ordered by distance (true) or not (false).

</details>

**Особенности применения**

- Эта функция аналогична функции collision_rectangle(), только вместо того, чтобы обнаруживать один экземпляр объекта/карту плитки при столкновении, она обнаруживает несколько вариантов объекта/карты плитки.
- Вы также представляете список DS, так что значения идентификатора любого объекта (или картотек), вступающего в коллекцию вызова объекта, будут добавлены в конец данного списка.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-b92332cf8c06) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/collision_rectangle_list.htm)

## motion_add

`motion_add(dir, speed)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция изменяет текущее направление и скорость объекта, проводящего код, объединяя значения, данные с текущими значениями. Если вы хотите просто изменить эти значения, вы должны использовать функцию motion_set().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dir` | `Real` | Обязательный | Дополнительное направление. |
| `speed` | `Real` | Обязательный | Дополнительная скорость. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will modify the current direction and speed of the instance running the code, combining the values given with the current values. If you wish to simply change these values, you should be using the function motion_set().

`dir` — The added direction.

`speed` — The added speed.

</details>

**Особенности применения**

- Это эквивалентно расчету компонента x и y данной скорости в данном направлении, а затем их добавлению к скорости h и v.
- Если вы хотите просто установить скорость вместо постепенного ускорения, используйте motion_set().

[Карточка темы](../Темы/Movement_And_Collisions.md#p-327ad03686ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_add.htm)

## motion_set

`motion_set(dir, speed)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция устанавливает новое направление движения и новую скорость к объекту, осуществляющему код. Заметьте, что это не увеличивает текущую скорость и направление объекта (для того, чтобы вы использовали motion_add()), а скорее подталкивает его к новым настройкам.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dir` | `Real` | Обязательный | Новое направление. |
| `speed` | `Real` | Обязательный | Новая скорость. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets a new direction of movement and a new speed to the instance running the code. Note that this does not add to the instance's current speed and direction (for that you would use motion_add()) but rather forces it to the new settings.

`dir` — The new direction.

`speed` — The new speed.`

</details>

**Особенности применения**

- Этот код позволит объекту изменять скорость и направление с помощью случайных интервалов.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-ba08fd083e60) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/motion_set.htm)

## move_and_collide

`move_and_collide(dx, dy, obj, [num_iterations], [xoff], [yoff], [max_x_distance], [max_y_distance])` → `Array`

**Статус** — Pure=`false`.

С помощью функции можно приказать объекту двигаться в направлении, разрешать столкновения по пути и указывать направление, в котором объект попытается двигаться, чтобы преодолеть препятствия, тем самым давая возможность пересечь склоны или небольшие ступеньки. Возвращает множество объектов, с которыми он столкнулся.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dx` | `Real` | Обязательный | x компонент направления для движения. |
| `dy` | `Real` | Обязательный | y компонент направления, чтобы двигаться. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Constant.All,Array` | Обязательный | Объект, с которым можно проверить на столкновение. |
| `num_iterations` | `Real,undefined` | Необязательный | Число шагов, в которые движение будет разбито для разрешения столкновений, по умолчанию до 4 |
| `xoff` | `Real,undefined` | Необязательный | Для устранения препятствий используется элемент направления x, который должен быть направлен на движение. |
| `yoff` | `Real,undefined` | Необязательный | y - элемент направления движения, который должен быть направлен на предотвращение возникновения препятствий. |
| `max_x_distance` | `Real` | Необязательный | Максимальное расстояние в направлении х двигается в направлении объекта. При отсутствии зажима менее 0. |
| `max_y_distance` | `Real` | Необязательный | Максимальное расстояние в направлении y двигается в направлении объекта. При отсутствии зажима менее 0. |

Подсказка имён компилятора — `move_and_collide(dx,dy,obj,[num_iterations], [xoff],[yoff],[max_x_move],[max_y_move])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can tell an instance to move in a direction, resolving collisions on the way and specify a direction in which the instance will attempt to move to get past obstacles, thus allowing traversal of slopes or small steps. Returns an array of instances that it has collided with.

`dx` — The x component of direction to move in.

`dy` — The y component of direction to move in.

`obj` — The object to check for collisions with.

`num_iterations` — The number of steps the motion will be broken down into to resolve collisions, defaults to 4

`xoff` — The x component of direction to move to attempt to avoid obstacles. If not specified the perpendicular to the direction of movement is used.

`yoff` — The y component of direction to move to attempt to avoid obstacles. If not specified the perpendicular to the direction of movement is used.

`max_x_distance` — The maximum distance in the x direction the instance will move. If less than 0 no clamping is performed.

`max_y_distance` — The maximum distance in the y direction the instance will move. If less than 0 no clamping is performed.

</details>

**Особенности применения**

- Примечание Эта функция не возвращает все возможные случаи/карты, с которыми она могла бы столкнуться в данном положении, вместо этого она возвращает только те карты/карты плит, которые повлияли на ее движение, пока не будет необходимости в проведении проверок на столкновение. Для проверки всех возможных столкновений с маской примера см. пример_place_list.
- ПРИМЕЧАНИЕ Эта функция предусматривает использование маски для обнаружения столкновения с помощью спрайтного изображения объекта для проверки на столкновение (более подробную информацию см. в разделе Sprite Editor).
- Он позволяет объекту двигаться во время движения склона или небольших шагов, которые в противном случае не позволили бы ему двигаться.
- Функция возвращает массив, содержащий идентификаторы объектов и картонные карты, с которыми она сталкивалась.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-1163c4d6ba41) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_and_collide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_and_collide.htm)

## move_bounce_all

`move_bounce_all(adv)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно заказать экземпляр объекта для отскакивания всех объектов в комнате, за исключением тех, которые не имеют спринтного изображения или индекса маски. Вы также можете сказать ему, чтобы он использовал точную проверку столкновения при включении, но знайте, что это требует, чтобы все объектные примеры были включены в точные маски и значительно замедлит вашу игру, когда много объектов связано с объемом обработки, которое нужно сделать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `adv` | `Bool` | Обязательный | Позволить ли нам прыгать вперед (на самом деле) или нет (неправда). |

Подсказка имён компилятора — `move_bounce_all(advanced)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can command an instance to bounce off all instances within the room, with the only exception being those that have no sprite or mask index assigned to them. You can also tell it to use precise collision checking when enabled, but be aware that this requires all instances to have precise masks enabled and will greatly slow down your game when many instances are involved due to the amount of processing that has to be done.

`adv` — Whether to enable advanced bouncing (true) or not (false).

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-66b140c96f89) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_all.htm)

## move_bounce_solid

`move_bounce_solid(adv)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно заказать экземпляр объекта, чтобы отскакивать только те примеры объекта, которые обозначены как твердые внутри комнаты. Вы также можете сказать ему, чтобы он использовал точную проверку столкновения при включении, но знайте, что это требует, чтобы все экземпляры объекта были включены в точные маски, и значительно замедлит вашу игру, когда существует множество случайностей объекта из-за объема обработки, которое необходимо сделать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `adv` | `Bool` | Обязательный | Позволить ли нам прыгать вперед (на самом деле) или нет (неправда). |

Подсказка имён компилятора — `move_bounce_solid(advanced)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can command an instance to bounce off only those instances marked as solid within the room. You can also tell it to use precise collision checking when enabled, but be aware that this requires all instances to have precise masks enabled and will greatly slow down your game when many instances are involved due to the amount of processing that has to be done.

`adv` — Whether to enable advanced bouncing (true) or not (false).

</details>

**Особенности применения**

- Это позволит неточенно отскакивать от объектов, помеченных как "твердые".

[Карточка темы](../Темы/Movement_And_Collisions.md#p-cdebcb972996) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_bounce_solid.htm)

## move_contact_all

`move_contact_all(dir, maxdist)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция двигает объект, запускающий код, определенное число пикселей в заданном направлении до тех пор, пока он не встретит любой другой объект с действительной маской. Вы можете использовать -1 или 0 для maxdist по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей до тех пор, пока он не выйдет из столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dir` | `Real` | Обязательный | Направление для переезда. |
| `maxdist` | `Real` | Обязательный | Максимальное расстояние, которое может пройти объект (-1 или 0 значение по умолчанию 1000 пикселей). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will move the instance running the code a set number of pixels in the specified direction until it meets any other instance with a valid mask. You can use -1 or 0 for the maxdist being a default 1000px, i.e.: GameMaker will move the instance continually up 1000 pixels until it is out of collision.

`dir` — The direction to move in.

`maxdist` — The maximum distance the object can travel (-1 or 0 a default value of 1000 pixels).

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-ad6115a18ef6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_all.htm)

## move_contact_solid

`move_contact_solid(dir, maxdist)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция двигает объектный случай, выполняющий код, определенное число пикселей в заданном направлении до тех пор, пока он не достигнет объекта с твердым флагом true. Вы можете использовать -1 или 0 для максиста по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей, пока он не выйдет из столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dir` | `Real` | Обязательный | Направление для переезда. |
| `maxdist` | `Real` | Обязательный | Максимальное расстояние, которое может пройти объект (-1 или 0 значение по умолчанию 1000 пикселей). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will move the instance running the code a set number of pixels in the specified direction until it meets an instance with solid flagged as true. You can use -1 or 0 for the maxdist being a default 1000px, i.e.: GameMaker will move the instance continually up 1000 pixels until it is out of collision.

`dir` — The direction to move in.

`maxdist` — The maximum distance the object can travel (-1 or 0 a default value of 1000 pixels).

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-6a6dbc983dd7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_contact_solid.htm)

## move_outside_all

`move_outside_all(dir, maxdist)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сказать объекту, чтобы он выезжал из столкновения в любом направлении и любое число пикселей для каждой ступеньки с значением -1 или 0 для максиста по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей до тех пор, пока он не выйдет из столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dir` | `Real` | Обязательный | Направление для переезда. |
| `maxdist` | `Real` | Обязательный | Максимальное расстояние, которое может пройти объект (-1 или 0 значение по умолчанию 1000 пикселей). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can tell an instance to move out of a collision in any direction and any number of pixels each step, with a value of -1 or 0 for the maxdist being a default 1000px, i.e.: GameMaker will move the instance continually up 1000 pixels until it is out of collision.

`dir` — The direction to move in.

`maxdist` — The maximum distance the object can travel (-1 or 0 a default value of 1000 pixels).

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-23457c1ca27e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_all.htm)

## move_outside_solid

`move_outside_solid(dir, maxdist)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сказать объекту, чтобы он переместился из столкновения с любым объектом, помеченным как твердый в любом направлении, и любым количеством пикселей каждой ступеньки, с значением -1 или 0 для максиста по умолчанию 1000px, т.е. GameMaker будет постоянно двигать объект в 1 000 пикселей до тех пор, пока он не выйдет из столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dir` | `Real` | Обязательный | Направление для переезда. |
| `maxdist` | `Real` | Обязательный | Максимальное расстояние, которое может пройти объект (-1 или 0 значение по умолчанию 1000 пикселей). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can tell an instance to move out of a collision with any instance flagged as solid in any direction and any number of pixels each step, with a value of -1 or 0 for the maxdist being a default 1000px, i.e.: GameMaker will move the instance continually up 1000 pixels until it is out of collision.

`dir` — The direction to move in.

`maxdist` — The maximum distance the object can travel (-1 or 0 a default value of 1000 pixels).

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-15a8ae0cb896) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_outside_solid.htm)

## move_random

`move_random(hsnap, vsnap)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить случайный экземпляр объекта в любой точке комнаты, но привести его в соответствие с "невидимой" сеткой. Таким образом, значение 32 для hsnap и vsnap будет устанавливать объектную сетку в случайном положении, которое соответствует сетке 32x32 квадратов (вы можете установить эти значения на 1 для определения положения где угодно в комнате).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `hsnap` | `Real` | Обязательный | Горизонтальный срыв (размер в пикселях между "клетками"). |
| `vsnap` | `Real` | Обязательный | Вертикальный срыв (размер в пикселях между "клетками"). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the instance to a position anywhere in the room, but aligned to an "invisible" grid. So a value of 32 for the hsnap and vsnap will set the instance to a random position that is aligned to a grid of 32x32 squares (you can set these values to 1 to get a position anywhere in the room).

`hsnap` — The horizontal snapping (the size in pixels between "cells").

`vsnap` — The vertical snapping (the size in pixels between "cells").

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция будет сжиматься в одних и тех же позициях каждый раз, когда игра запускается снова из-за того, что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения в начале игры.
- Это переведет объект в случайное положение в любой точке комнаты, когда космический ключ нажат.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-46aec0e7a0ba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_random.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_random.htm)

## move_snap

`move_snap(hsnap, vsnap)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для "стирания" объекта в сетку определенного размера. Пример объекта будет сложен до ближайшего соответствующего положения на "невидимой" сетке, которое определяют значения hsnap и vsnap.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `hsnap` | `Real` | Обязательный | Горизонтальный срыв (размер в пикселях между "клетками"). |
| `vsnap` | `Real` | Обязательный | Вертикальный срыв (размер в пикселях между "клетками"). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to "snap" the instance to a grid of a given size. The instance will be snapped to the nearest corresponding position on the "invisible" grid that the hsnap and vsnap values define.

`hsnap` — The horizontal snapping (the size in pixels between "cells").

`vsnap` — The vertical snapping (the size in pixels between "cells").

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-e032c85ffc6e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_snap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_snap.htm)

## move_towards_point

`move_towards_point(x, y, sp)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция говорит объекту, осуществляющему код, двигаться к заданной точке с установленной скоростью.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение точки x, чтобы двигаться в сторону. |
| `y` | `Real` | Обязательный | Положение точки y, чтобы двигаться к ней. |
| `sp` | `Real` | Обязательный | Скорость движения в пикселях на шаг. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function tells the instance running the code to move towards a set point at a set speed.

`x` — The x position of the point to move towards.

`y` — The y position of the point to move towards.

`sp` — The speed to move at in pixels per step.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция устанавливает скорость объекта, так что даже если вы прекратите использовать этот код, объект будет продолжать двигаться в предыдущем направлении, поэтому необходимо установить скорость объекта до 0, если вы хотите остановить его. См. пример кода ниже.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-5e06e75d143a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_towards_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_towards_point.htm)

## move_wrap

`move_wrap(hor, vert, margin)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет автоматически "упаковывать" объект, который оставил комнату на горизонтальной или вертикальной (или обеих) оси. Вы можете указать расстояние за краями комнаты для этого, и когда объект переместится за пределы этого поля GameMaker, автоматически завернет его обратно в комнату с другой стороны.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `hor` | `Bool` | Обязательный | Горизонтально ли (правильно) завернуть (ложно)? |
| `vert` | `Bool` | Обязательный | Вращение вертикально (правда) или нет (ложное). |
| `margin` | `Real` | Обязательный | Как далеко за пределами комнаты, в пикселях, объект должен начинать обертку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will automatically "wrap" an instance that has left the room on either the horizontal or vertical (or both) axis. You can specify a margin outside the edges of the room for this to occur, and when the instance has travelled outside of that margin GameMaker will automatically wrap it back into the room at the other side.

`hor` — Whether to wrap horizontally (true) or not (false).

`vert` — Whether to wrap vertically (true) or not (false).

`margin` — How far outside the room, in pixels, the object must be to initiate wrapping.

</details>

**Особенности применения**

- Таким образом объект завернется горизонтально, но не вертикально, когда он находится по своей ширине изображения снаружи комнаты.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-b38599afcb53) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/move_wrap.htm)

## mp_grid_add_cell

`mp_grid_add_cell(id, h, v)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция обозначает отдельную клетку в данной MP-сети как «запрещенную» что означает, что функции поиска пути никогда не пересекут ее.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `h` | `Real` | Обязательный | Горизонтальное положение ячейки в сетке |
| `v` | `Real` | Обязательный | Вертикальное положение ячейки в сетке |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function marks an individual cell within the given MP grid as "forbidden" meaning that the path finding functions will not ever cross it.

`id` — Index of the MP grid that is to be used

`h` — Horizontal position of the cell in the grid

`v` — Vertical position of the cell in the grid

</details>

**Особенности применения**

- Как вы видите, mp_grid пронумерован как серия клеток (начинается с 0,0 в верхнем левом углу), и когда вы помещаете эту сетку над комнатой, существует прямая корреляция между координатами комнаты (которые также начинаются с 0,0 в верхнем левом углу) и клетками внутри сетки.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-71c4e072a8df) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_cell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_cell.htm)

## mp_grid_add_instances

`mp_grid_add_instances(id, obj, prec)` → `Undefined`

**Статус** — Pure=`false`.

В этой функции используется маска для обнаружения столкновения объекта (определяемая свойствами скрипта или индексом маски вызова объекта) для обозначения клеток как запрещенных или не в сети MP, где запрещенные клетки не могут пересекаться ни одной из функций определения пути. Вы можете указать в функции, следует ли рассматривать точные столкновения, и запрещенные клетки будут меняться в зависимости от этой настройки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `obj` | `Asset.GMObject,Id.Instance` | Обязательный | Объектный индекс или объектный пример идентификатор объекта, который будет добавлен в сетку MP |
| `prec` | `Bool` | Обязательный | Основана ли проверка на столкновениях между пикселем и идеальным действием (true = медленно) или на его граничном ящике в целом (false = быстро). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function uses the instance collision mask (decided by the sprite properties or the mask index of the calling instance) to mark cells as forbidden or not in an MP grid, where forbidden cells cannot be crossed by any of the pathfinding functions. You can specify in the function whether to consider precise collisions or not and the forbidden cells marked will change depending on this setting.

`id` — Index of the MP grid that is to be used

`obj` — Object index, or instance id, of the instances to be added into the MP grid

`prec` — Whether the check is based on pixel-perfect collisions (true = slow) or its bounding box in general (false = fast).

</details>

**Особенности применения**

- Добавить в сетку MP два случая объекта, используя функцию mp_grid_add_instances(), с точным определением true.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-e5d31055751a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_instances.htm)

## mp_grid_add_rectangle

`mp_grid_add_rectangle(id, x1, y1, x2, y2)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция берет прямоугольник в координатах комнат и обозначает все ячейки сетки MP, которые "прикасаются" к этому прямоугольнику как запрещенные, что означает, что функции определения путей не могут пересекать их.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `x1` | `Real` | Обязательный | Для проверки координаты x левой стороны прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны прямоугольника для проверки. |
| `x2` | `Real` | Обязательный | Для проверки координаты x правой стороны прямоугольника. |
| `y2` | `Real` | Обязательный | Для проверки координаты x нижней стороны прямоугольника. |

Подсказка имён компилятора — `mp_grid_add_rectangle(id,left,top,right,bottom)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes a rectangle in room coordinates and marks all MP grid cells that "touch" that rectangle as forbidden, meaning that the pathfinding functions cannot cross them.

`id` — Index of the MP grid that is to be used

`x1` — The x coordinate of the left side of the rectangle to check.

`y1` — The y coordinate of the top side of the rectangle to check.

`x2` — The x coordinate of the right side of the rectangle to check.

`y2` — The x coordinate of the bottom side of the rectangle to check.

</details>

**Особенности применения**

- Ниже приводится изображение, иллюстрирующее, как это работает:
- Как видите, прямоугольник, определенный (50, 90) - (200, 180), обозначает все эквивалентные ячейки сетки MP, которые он касается как запрещенные.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-dc8568a5ab9d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_add_rectangle.htm)

## mp_grid_clear_all

`mp_grid_clear_all(id)` → `Bool`

**Статус** — Pure=`false`.

Эта функция очищает MP-сеть от всех "запрещенных" клеток.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function clears an MP grid of all "forbidden" cells.

`id` — Index of the MP grid that is to be used

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-3097fc4cc8cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_all.htm)

## mp_grid_clear_cell

`mp_grid_clear_cell(id, h, v)` → `Bool`

**Статус** — Pure=`false`.

Эта функция очищает конкретную "клетку" сетки MP. Клетки рассчитываются не как координаты комнат, а скорее как координаты сетки, где (0, 0) является верхним левым углом сетки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `h` | `Real` | Обязательный | Горизонтальное положение ячейки для очистки |
| `v` | `Real` | Обязательный | вертикальное положение ячейки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function clears a specific "cell" of an MP grid. Cells are not calculated as room coordinates, but rather as grid coordinates, where (0, 0) is the top-left corner of the grid.

`id` — Index of the MP grid that is to be used

`h` — Horizontal position of the cell to clear

`v` — vertical position of the cell to clear

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-a167e8c35790) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_cell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_cell.htm)

## mp_grid_clear_rectangle

`mp_grid_clear_rectangle(id, x1, y1, x2, y2)` → `Bool`

**Статус** — Pure=`false`.

С помощью функции можно определить область в координатах комнат, которая затем очистит соответствующие клетки в заданной MP-сети. Даже если клетка частично попадает в определенную прямоугольную область, она будет очищена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `x1` | `Real` | Обязательный | Для проверки координаты x левой стороны прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны прямоугольника для проверки. |
| `x2` | `Real` | Обязательный | Для проверки координаты x правой стороны прямоугольника. |
| `y2` | `Real` | Обязательный | Для проверки координаты x нижней стороны прямоугольника. |

Подсказка имён компилятора — `mp_grid_clear_rectangle(id,left,top,right,bottom)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can define an area in room coordinates which will then clear the corresponding cells in the specified MP grid. Even if a cell partially falls within the defined rectangular region it will be cleared.

`id` — Index of the MP grid that is to be used

`x1` — The x coordinate of the left side of the rectangle to check.

`y1` — The y coordinate of the top side of the rectangle to check.

`x2` — The x coordinate of the right side of the rectangle to check.

`y2` — The x coordinate of the bottom side of the rectangle to check.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-02f1455fc379) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_clear_rectangle.htm)

## mp_grid_create

`mp_grid_create(left, top, hcells, vcells, cellwidth, cellheight)` → `Id.MpGrid`

**Статус** — Pure=`false`.

Эта функция создает MP-сеть для функций планирования движения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `left` | `Real` | Обязательный | Запуск координат x сети MP в комнате |
| `top` | `Real` | Обязательный | Начинается y координаты сети MP в комнате |
| `hcells` | `Real` | Обязательный | Количество горизонтальных клеток, которые будут содержаться в сети MP |
| `vcells` | `Real` | Обязательный | Количество вертикальных клеток, которые будут содержаться в MP-сети |
| `cellwidth` | `Real` | Обязательный | Ширина (в пикселях) каждой отдельной ячейки сетки MP |
| `cellheight` | `Real` | Обязательный | Высота (в пикселях) каждой отдельной ячейки сетки MP |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates an MP grid for the motion planning functions.

`left` — Starting x coordinate of the MP grid in the room

`top` — Starting y coordinate of the MP grid in the room

`hcells` — Number of horizontal cells that the MP grid will contain

`vcells` — Number of vertical cells that the MP grid will contain

`cellwidth` — The width (in pixels) of each individual cell of the MP grid

`cellheight` — The height (in pixels) of each individual cell of the MP grid

</details>

**Особенности применения**

- Функция возвращает индекс, который должен храниться в переменной для использования во всех других функциях сетки MP.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-c92661d2f312) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_create.htm)

## mp_grid_destroy

`mp_grid_destroy(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожает существующую MP-сеть и освобождает используемую ею память.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая подлежит уничтожению |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function destroys the given MP grid and frees up the memory used by it.

`id` — Index of the MP grid that is to be destroyed

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ С использованием функций mp_grid_* на сетке после ее уничтожения приведет к ошибке.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-a5296ac6a3dd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_destroy.htm)

## mp_grid_draw

`mp_grid_draw(id)` → `Bool`

**Статус** — Pure=`false`.

Эта функция нарисует указанную MP-сеть, отметив свободные клетки как зеленые и запрещенные клетки как красные.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет выбрана |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws the specified MP grid, marking free cells as green and forbidden cells as red.

`id` — Index of the MP grid that is to be drawn

</details>

**Особенности применения**

- Эта функция необходима как отладочный инструмент, но следует отметить, что она очень медленная и работает только в случае Draw случая объекта, и что вы можете установить альфа-привод для изменения дымности сетки, что позволит нарисовать ее как наложение и увидеть, что на самом деле находится в комнате одновременно.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-b7df16db3452) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_draw.htm)

## mp_grid_get_cell

`mp_grid_get_cell(id, x1, y1)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает, установлен ли MP- квадрат сеточной ячейки как занятой или нет. Если она была занята или проверяемое положение выходит из границ сетки, функция возвращается -1, иначе она возвратит 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `x1` | `Real` | Обязательный | Координаты x сетки для проверки. |
| `y1` | `Real` | Обязательный | Координаты y сетки проверяют. |

Подсказка имён компилятора — `mp_grid_get_cell(id,h,v)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether the given MP grid cell is flagged as occupied or not. If it has been occupied or the position being checked is out of the grid's bounds, the function will return -1, otherwise it will return 0.

`id` — Index of the MP grid that is to be used

`x1` — The x coordinate of the grid to check.

`y1` — The y coordinate of the grid to check.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-a486ee46df5d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_get_cell.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_get_cell.htm)

## mp_grid_path

`mp_grid_path(id, path, x start, y start, xgoal, ygoal, allowdiag)` → `Bool`

**Статус** — Pure=`false`.

Эта функция создает путь, который будет проходить через данную сетку MP от начальной точки до финальной точки, избегая любых препятствий, которые были добавлены в сетку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `path` | `Asset.GMPath` | Обязательный | указатель пути, который должен использоваться функцией |
| `x start` | `Real` | Обязательный | Запуск x координат нового пути |
| `y start` | `Real` | Обязательный | Начинать y координаты нового пути |
| `xgoal` | `Real` | Обязательный | Завершение координации х нового пути |
| `ygoal` | `Real` | Обязательный | Завершение y координации нового пути |
| `allowdiag` | `Bool` | Обязательный | Указать, допускаются ли диагональные перемещения вместо только горизонтальных или вертикальных |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a path that will navigate through the given MP grid from a start point to a finish point, avoiding any obstacles that have been added into the grid.

`id` — Index of the MP grid that is to be used

`path` — index of the path that is to be used by the function

`x start` — Starting x coordinate of the new path

`y start` — Starting y coordinate of the new path

`xgoal` — Finishing x coordinate of the new path

`ygoal` — Finishing y coordinate of the new path

`allowdiag` — Indicates whether diagonal moves are allowed instead of just horizontal or vertical

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Путь должен быть создан ранее (либо в коде с path_add, либо в качестве актива) и будет заменен маршрутом, создаваемым этой функцией.
- Аргументы xstart и ystart указывают на начало пути в координатах комнат, а аргументация xgoal, y goal указывает пункт назначения.
- Как вы видите, в сетку были добавлены объекты MP-образной сетки, что означает, что любой созданный путь должен быть обойден.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-00acc3d0d8f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_path.htm)

## mp_grid_to_ds_grid

`mp_grid_to_ds_grid(source, destination)` → `Bool`

**Статус** — Pure=`false`.

Эта функция копирует указанную сетку MP в сетку DS. Клетка в сетке DS будет содержать значение -1, если она установлена как занятое в сетке MP, или 0, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `source` | `Id.MpGrid` | Обязательный | Индекс сетки MP, которая будет использоваться |
| `destination` | `Id.DsGrid` | Обязательный | Индекс сетки ДС, которая будет использоваться для копирования данных сетки. |

Подсказка имён компилятора — `mp_grid_to_ds_grid(src,dest)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function copies the given MP grid into a DS grid. A cell in the DS grid will contain the value -1 if it's flagged as occupied in the MP grid, or 0 if it isn't.

`source` — Index of the MP grid that is to be used

`destination` — Index of the DS grid that is to be used to copy the grid data to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для преобразования из сетки MP в сетку DS см. ds_grid_to_mp_grid.
- Сертификация DS и MP должна иметь одинаковую ширину и высоту. Если размеры сетки не совпадают, преобразование не сработает и ошибка "Эрор, размер сетки не соответствует" будет выброшена.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-54c2acc1fb95) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_to_ds_grid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_grid_to_ds_grid.htm)

## mp_linear_path

`mp_linear_path(path, xgoal, ygoal, stepsize, checkall)` → `Bool`

**Статус** — Pure=`false`.

Эта функция вычисляет прямой путь от текущей позиции объекта до заданной целевой позиции. Путь может быть заблокирован всеми точками объекта или только твердыми.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `Asset.GMPath` | Обязательный | Указатель используемого пути. |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `checkall` | `Bool` | Обязательный | Проверьте на предмет столкновения со всеми случаями (правда) или только с твердыми (ложно). |

Подсказка имён компилятора — `mp_linear_path(path,xg,yg,stepsize,checkall)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function computes a straight line path from the current instance position to the given target position. The path may be blocked by all instances or just solid ones.

`path` — The index of the path to be used.

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`checkall` — Whether to check for collisions with all instances (true) or just solid ones (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не двигает объект. Она устанавливает только путь, и вы должны использовать функции Путь для перемещения.
- Он использует указанный размер ступеньки, такой же, как и в функции mp_linear_step.
- Это дает объекту возможность проверить и посмотреть, есть ли линейный путь от его нынешнего положения до позиции объекта в obj_player.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-54c972031517) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path.htm)

## mp_linear_path_object

`mp_linear_path_object(path, xgoal, ygoal, stepsize, obj)` → `Bool`

**Статус** — Pure=`false`.

Эта функция вычисляет прямой путь от текущей позиции объекта в заданное положение цели. Путь может быть блокирован в случае объекта, в отдельном случае объекта или во всех случаях объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `Asset.GMPath` | Обязательный | Указатель используемого пути |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `obj` | `Asset.GMObject,Id.Instance` | Обязательный | Объект, который блокирует путь. Может быть индекс объекта, идентификатор объекта или специальное ключевое слово , все |

Подсказка имён компилятора — `mp_linear_path_object(path,xg,yg,stepsize,obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function computes a straight line path from the current instance position to the given target position. The path may be blocked by instances of a given object, by a single instance or by all instances.

`path` — The index of the path to be used

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`obj` — The object that is to block the path. Can be an object index, an instance id or the special keyword ,all

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не двигает объект. Она устанавливает только путь, и вы должны использовать функции Путь для перемещения.
- Функция использует указанный размер ступеньки, такой же, как и в функции mp_linear_step.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-5dcb4678b31b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_path_object.htm)

## mp_linear_step

`mp_linear_step(xgoal, ygoal, stepsize, checkall)` → `Bool`

**Статус** — Pure=`false`.

С этой функцией вы приказываете объекту сделать "шаж" к заданному положению цели. Объект может остановиться при столкновении со всеми или только твердыми точками объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `checkall` | `Real` | Обязательный | Проверить все случаи (правда) или только твердые (ложные). |

Подсказка имён компилятора — `mp_linear_step(x,y,speed,checkall)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you tell an instance to take a "step" towards the given target position. The instance may stop at a collision with all instances or just solid ones.

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`checkall` — Whether to check all instances (true) or just solid ones (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не пытается совершить объезд, если она сталкивается с препятствием, она просто не работает и прекращает движение.
- Размер ступеньки (т.е. сколько пикселей объект должен двигать каждый шаг) обозначается размером ступеньки, и если объект уже находится в положении, он остановится и не будет двигаться дальше, вопреки другим, более простым функциям, как move_towards_point.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-0a601bc19dda) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step.htm)

## mp_linear_step_object

`mp_linear_step_object(xgoal, ygoal, stepsize, obj)` → `Bool`

**Статус** — Pure=`false`.

С этой функцией вы приказываете объекту сделать "шаж" к заданному положению цели. Объект может остановиться при столкновении со случаями объекта данного объекта, с одной точкой объекта или со всеми точками объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `obj` | `Asset.GMObject,Id.Instance` | Обязательный | Объект, который блокирует путь. Может быть индекс объекта, идентификатор объекта или специальное ключевое слово. |

Подсказка имён компилятора — `mp_linear_step_object(x,y,speed,obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you tell an instance to take a "step" towards the given target position. The instance may stop at a collision with instances of a given object, with a single instance or with all instances.

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`obj` — The object that is to block the path. Can be an object index, an instance id or the special keyword, all

</details>

**Особенности применения**

- Размер ступеньки (т.е. сколько пикселей объект должен двигать каждый шаг) обозначается размером ступеньки, и если объект уже находится в положении, он остановится и не будет двигаться дальше, вопреки другим, более простым функциям, как move_towards_point.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-61265262a2b0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_linear_step_object.htm)

## mp_potential_path

`mp_potential_path(path, xgoal, ygoal, stepsize, factor, checkall)` → `Bool`

**Статус** — Pure=`false`.

Эта функция вычисляет путь для объекта от его текущего положения и ориентации к позиции, определенной xgoal,y goal аргументации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `Asset.GMPath` | Обязательный | указатель пути, который должен использоваться функцией |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `factor` | `Real` | Обязательный | Это число используется для предотвращения бесконечной петли. Оно должно быть больше 1. Дополнительная информация приводится в описании функции. |
| `checkall` | `Bool` | Обязательный | Проверить все случаи (правда) или только твердые (ложные). |

Подсказка имён компилятора — `mp_potential_path(path,xg,yg,stepsize,factor,checkall)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function computes a path for the instance from its current position and orientation to the position specified by the xgoal,ygoal arguments.

`path` — index of the path that is to be used by the function

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`factor` — This number is used to prevent an infinite loop. It should be larger than 1. See the function description for more information.

`checkall` — Whether to check all instances (true) or just solid ones (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не двигает объект. Она устанавливает только путь, и вы должны использовать функции Путь для перемещения.
- Функция использует указанный размер ступеньки, пытаясь избежать столкновения либо со всеми предметами, либо только с теми, которые обозначены как твердые.
- Чтобы избежать функции, которая продолжает вычислять навсегда, вам нужно предоставить коэффициент больше 1 - функция останавливается и сообщает о неисправности, если она не может найти путь короче этого фактора, умноженный на расстояние между началом и целью.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-bb32aaf1b10a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path.htm)

## mp_potential_path_object

`mp_potential_path_object(path, xgoal, ygoal, stepsize, factor, obj)` → `Bool`

**Статус** — Pure=`false`.

Эта функция вычисляет путь для объекта от его текущего положения и ориентации к положению, указанному xgoal, y goal аргументации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `Asset.GMPath` | Обязательный | указатель пути, который должен использоваться функцией |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `factor` | `Real` | Обязательный | Это число используется для предотвращения бесконечной петли. Оно должно быть больше 1. Дополнительная информация приводится в описании функции. |
| `obj` | `Id.Instance,Asset.GMObject,Constant.All` | Обязательный | Объект, который блокирует путь. Может быть индекс объекта, идентификатор объекта или специальное ключевое слово , все |

Подсказка имён компилятора — `mp_potential_path_object(path,xg,yg,stepsize,factor,obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function computes a path for the instance from its current position and orientation to the position specified by the xgoal, ygoal arguments.

`path` — index of the path that is to be used by the function

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`factor` — This number is used to prevent an infinite loop. It should be larger than 1. See the function description for more information.

`obj` — The object that is to block the path. Can be an object index, an instance id or the special keyword ,all

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не двигает объект. Она устанавливает только путь, и вы должны использовать функции Путь для перемещения.
- Функция использует указанный размер ступеньки, пытаясь избежать столкновения с образцами объекта, указанными аргументом "obj".
- Чтобы избежать функции, которая продолжает вычислять навсегда, вам нужно предоставить коэффициент больше 1 - функция останавливается и сообщает о неисправности, если она не может найти путь короче этого фактора, умноженный на расстояние между началом и целью.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-8c6d6eec9f8d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_path_object.htm)

## mp_potential_settings

`mp_potential_settings(maxrot, rotstep, ahead, onspot)` → `Undefined`

**Статус** — Pure=`false`.

Функции mp_potential_* выполняют свою работу с использованием ряда параметров, которые могут быть изменены с помощью этой функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `maxrot` | `Real` | Обязательный | Число градусов по обе стороны направления, которое объект может поворачиваться на ступеньке |
| `rotstep` | `Real` | Обязательный | Число градусов по обе стороны направления, которое может проверить объект на столкновение |
| `ahead` | `Real` | Обязательный | Число шагов вперед, которые объект может проверить на столкновение. Более крупные значения медленнее, чем более низкие. |
| `onspot` | `Bool` | Обязательный | Использовать это, чтобы позволить объекту поворачиваться на месте, когда путь не найден (true) или нет (false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

The mp_potential_* functions do their work using a number of parameters that can be changed using this function.

`maxrot` — The number of degrees either side of the current direction that the instance can rotate in a step

`rotstep` — The number of degrees either side of the current direction that the instance can check for a collision

`ahead` — The number of steps ahead that the instance can check for a collision. Larger values are slower than lower ones.

`onspot` — Use this to allow the instance to rotate on the spot when no path is found (true) or not (false)

</details>

**Особенности применения**

- mp_potential_ функции выполняют свою работу с использованием ряда параметров, которые могут быть изменены с помощью этой функции.
- Объект имеет текущее направление движения, и максрот (значение по умолчанию 30) указывает, как сильно он может изменять направление с обеих сторон этого направления в один шаг.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-135d454198dd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_settings.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_settings.htm)

## mp_potential_step

`mp_potential_step(xgoal, ygoal, stepsize, checkall)` → `Bool`

**Статус** — Pure=`false`.

Эта функция позволяет объекту сделать шаг в направлении конкретного положения, определяемого целью xgoal/y, и при этом попытаться избежать препятствий.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `checkall` | `Bool` | Обязательный | Проверить все случаи (правда) или только твердые (ложные). |

Подсказка имён компилятора — `mp_potential_step(x,y,speed,checkall)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function lets the instance take a step towards a particular position defined by xgoal/ygoal, all the while trying to avoid obstacles.

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`checkall` — Whether to check all instances (true) or just solid ones (false).

</details>

**Особенности применения**

- Используйте mp_potential_settings для изменения параметров, используемых этой функцией, что влияет на то, как объект движется во избежание препятствий.
- Когда объект встретится с объектом (или любым объектом, когда висел true), он изменит направление движения, чтобы попытаться избежать этого объекта и передвигаться вокруг него.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-2fdb4a184084) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step.htm)

## mp_potential_step_object

`mp_potential_step_object(xgoal, ygoal, stepsize, obj)` → `Bool`

**Статус** — Pure=`false`.

Эта функция позволяет объекту сделать шаг в направлении конкретного положения, определяемого целью xgoal/y, и при этом попытаться избежать препятствий.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xgoal` | `Real` | Обязательный | Цель x. |
| `ygoal` | `Real` | Обязательный | Цель y. |
| `stepsize` | `Real` | Обязательный | Скорость, на которую движет объект в пикселях на шаг. |
| `obj` | `Id.Instance,Asset.GMObject,Constant.All` | Обязательный | Объект, который блокирует путь объекта, осуществляющего функцию. Может быть индекс объекта, идентификатор объекта или специальное ключевое слово , все. |

Подсказка имён компилятора — `mp_potential_step_object(x,y,speed,obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function lets the instance take a step towards a particular position defined by xgoal/ygoal, all the while trying to avoid obstacles.

`xgoal` — The target x position.

`ygoal` — The target y position.

`stepsize` — The speed the instance moves in pixels per step.

`obj` — The object that is to block the path of the instance running the function. Can be an object index, an instance id or the special keyword ,all.

</details>

**Особенности применения**

- Используйте mp_potential_settings для изменения параметров, используемых этой функцией, что влияет на то, как объект движется во избежание препятствий.
- Когда объектный случай встретит объектный пример объекта, указанный аргументом "obj", он изменит направление движения, чтобы попытаться избежать этого объекта и передвигаться вокруг него.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-f268e5907933) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Motion_Planning/mp_potential_step_object.htm)

## place_empty

`place_empty(x, y, [object_id])` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для проверки и определения того, будет ли случай вызова объекта вступать в коллизию с любым другим объектом объекта или со всеми примерами объекта в вашей игре. Для правильного разрешения этого столкновения в объекте, который запускает код, должна быть установлена действительный маска обнаружения столкновения (либо для самого изображения спрайта, либо через mask_index), и он будет регистрировать столкновения только с теми предметными примерами, которые также имеют действительные маски.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |
| `object_id` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Array` | Необязательный | Факультативная! |

Подсказка имён компилятора — `place_empty(x,y,obj*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check and see if the calling instance would collide with any other instance of an object or all instances in your game. For this collision to resolve correctly, the instance running the code must have a valid collision mask (either for the sprite itself, or through the mask_index) and it will only register collisions with those instances that also have a valid mask.

`x` — The x position to check.

`y` — The y position to check.

`object_id` — Optional! The object to check against.

</details>

**Особенности применения**

- Функция - это испытание при отсутствии столкновений, если вызовной экземпляр объекта должен быть установлен в определенном положении, и вы можете представить факультативный аргумент для уточнения проверки только для проверки, если положение не сопряжено со столкновениями с объектами данного типа.
- Проверка на столкновение будет либо точной, либо основанной на связующем ящике образца объекта, в зависимости от того, какая маска обнаружения столкновения была выбрана, но для того, чтобы точные столкновения сработали правильно, во всех сверках с объектом должны быть точны маски на столкновение.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-b9f1538d89bf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_empty.htm)

## place_free

`place_free(x, y)` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы проверить и проверить, будет ли случай вызова объекта вступать в коллизию с любым объектом, отмеченным как твердый в вашей игре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check and see if the calling instance would collide with any instance flagged as solid in your game.

`x` — The x position to check.

`y` — The y position to check.

</details>

**Особенности применения**

- Следует отметить, что для того, чтобы это сработало, объект, входящий в код, должен иметь действительный маску обнаружения столкновения (либо для самого изображения спрайта, либо через mask_index), и он будет регистрировать столкновения только с теми твердо помеченными предметными точками, которые также имеют действительные маски.
- Сама функция в основном работает, принимая объектный пример и проводя испытания на столкновение только с твердыми маркированными значками объекта, когда он установлен в положении, указанном аргументами x/y.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-21bbe84743c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_free.htm)

## place_meeting

`place_meeting(x, y, obj)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить положение для столкновения с другим образцом объекта или со всеми случайными примерами объекта с помощью маски для обнаружения столкновения объекта, которая управляет кодом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Array` | Обязательный | Пример объекта или объект для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a position for a collision with another instance or all instances of an object using the collision mask of the instance that runs the code.

`x` — The x position to check.

`y` — The y position to check.

`obj` — The instance or object to check for.

</details>

**Особенности применения**

- Когда вы используете это, вы фактически просите GameMaker перенести объект в новое положение, проверить на столкновение, вернуться назад и сказать, было ли найдено столкновение или нет.
- Это сработает для точных столкновений, но только в том случае, если как объект, так и объект, который проверяется, будут выбраны точные маски столкновения.
- Если вам нужен идентификатор объекта, с которым вы столкнетесь, вы должны использовать instance_place().

[Карточка темы](../Темы/Movement_And_Collisions.md#p-accefeddbd2b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_meeting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/place_meeting.htm)

## place_snapped

`place_snapped(hsnap, vsnap)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить и проверить, соответствует ли происхождение объекта (его положение x и y) сетке значениям hsnap и vsnap, указанным вами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `hsnap` | `Real` | Обязательный | Горизонтальный срыв для проверки. |
| `vsnap` | `Real` | Обязательный | Вертикальный срыв, чтобы проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check and see if the origin of an instance (its (x and y position) is aligned to a grid with the hsnap and vsnap values specified by you.

`hsnap` — The horizontal snapping to check.

`vsnap` — The vertical snapping to check.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-5fe9e0609958) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/place_snapped.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Movement/place_snapped.htm)

## point_in_circle

`point_in_circle(px, py, x1, y1, rad)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяется в том случае, если соответствующая точка находится в пределах данной зоны окружности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `px` | `Real` | Обязательный | Координаты x точки для проверки. |
| `py` | `Real` | Обязательный | Координаты точки y проверяются. |
| `x1` | `Real` | Обязательный | Координаты x центра окружности. |
| `y1` | `Real` | Обязательный | Координаты y центра окружности. |
| `rad` | `Real` | Обязательный | Радиус круга. |

Подсказка имён компилятора — `point_in_circle(px,py,cx,cy,rad)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if the given point falls within the given circular area.

`px` — The x coordinate of the point to check.

`py` — The y coordinate of the point to check.

`x1` — The x coordinate of the circle centre.

`y1` — The y coordinate of the circle centre.

`rad` — The radius of the circle.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-2ea63f79127b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_circle.htm)

## point_in_rectangle

`point_in_rectangle(px, py, x1, y1, x2, y2)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяется в том случае, если заданная точка находится в пределах данной прямоугольной зоны.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `px` | `Real` | Обязательный | Координаты x точки для проверки. |
| `py` | `Real` | Обязательный | Координаты точки y проверяются. |
| `x1` | `Real` | Обязательный | Для проверки координаты x левой стороны прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней стороны прямоугольника для проверки. |
| `x2` | `Real` | Обязательный | Для проверки координаты x правой стороны прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней стороны прямоугольника для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if the given point falls within the given rectangular area.

`px` — The x coordinate of the point to check.

`py` — The y coordinate of the point to check.

`x1` — The x coordinate of the left side of the rectangle to check.

`y1` — The y coordinate of the top side of the rectangle to check.

`x2` — The x coordinate of the right side of the rectangle to check.

`y2` — The y coordinate of the bottom side of the rectangle to check.

</details>

**Особенности применения**

- Этот короткий код проверяет положение мыши по определенной прямоугольной зоне и издает звук, если он находится в пределах.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-9a3bac3f8d14) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_rectangle.htm)

## point_in_triangle

`point_in_triangle(px, py, x1, y1, x2, y2, x3, y3)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, находится ли данный момент в пределах данной трехсторонней зоны.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `px` | `Real` | Обязательный | Координаты x точки для проверки. |
| `py` | `Real` | Обязательный | Координаты точки y проверяются. |
| `x1` | `Real` | Обязательный | Координаты x первого угла треугольника для проверки. |
| `y1` | `Real` | Обязательный | Координаты y первого угла треугольника для проверки. |
| `x2` | `Real` | Обязательный | Координаты x второго угла треугольника для проверки. |
| `y2` | `Real` | Обязательный | Координаты y второго угла треугольника для проверки. |
| `x3` | `Real` | Обязательный | Координаты x третьего угла треугольника для проверки. |
| `y3` | `Real` | Обязательный | Координаты y третьего угла треугольника для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if the given point falls within the given triangular area.

`px` — The x coordinate of the point to check.

`py` — The y coordinate of the point to check.

`x1` — The x coordinate of the first corner of the triangle to check.

`y1` — The y coordinate of the first corner of the triangle to check.

`x2` — The x coordinate of the second corner of the triangle to check.

`y2` — The y coordinate of the second corner of the triangle to check.

`x3` — The x coordinate of the third corner of the triangle to check.

`y3` — The y coordinate of the third corner of the triangle to check.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-f6cb04950943) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_triangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/point_in_triangle.htm)

## position_change

`position_change(x, y, obj, perf)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция проверяет положение для столкновения с любым объектом в данной точке, а если оно имеется, то оно изменяет все случаи столкновения объекта на объект выбранного объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Id.Instance` | Обязательный | х координаты того, где изменить случай столкновения объекта. |
| `y` | `Id.Instance` | Обязательный | Координаты y в том, где изменить случай столкновения объектов. |
| `obj` | `Asset.GMObject` | Обязательный | Новый объект, который вызывает объект, изменится. |
| `perf` | `Bool` | Обязательный | Провести ли новый объект Create событие (true) или нет (false). |

Подсказка имён компилятора — `position_change(x,y,obj,performevents)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check a position for a collision with any instances at the given point, and if there is one, it will change all instances in collision to be instances of the chosen object.

`x` — The x coordinate of where to change colliding instances.

`y` — The y coordinate of where to change colliding instances.

`obj` — The new object the calling object will change into.

`perf` — Whether to perform that new object's Create event (true) or not (false).

</details>

**Особенности применения**

- Это изменит все случаи столкновения объектов в точке (200 200 200) в объектный пример "obj_Bird", выполняя "obj_Bird" Create события для каждого из них в процессе.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-d8d3a1b19f9b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_change.htm)

## position_destroy

`position_destroy(x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция просто уничтожает все случаи столкновения объекта с указанным положением. Коллизии основаны на маске образцов объекта, и если какая-либо часть маски пересекается с контрольной точкой, то функция уничтожит этот экземпляр объекта. Объекты, уничтоженные таким образом, вызовут их разрушение и Clean Up событие.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты того, где уничтожить коллизию объектов. |
| `y` | `Real` | Обязательный | Координаты y, где уничтожить коллизию объектов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function simply destroys all instances that are found to be in collision with the specified position. Collisions are based on the mask of the instances, and if any part of the mask overlaps with the target point it then the function will destroy that instance. Instances destroyed in this way will trigger their Destroy and Clean Up events.

`x` — The x coordinate of where to destroy colliding instances.

`y` — The y coordinate of where to destroy colliding instances.

</details>

**Особенности применения**

- Это уничтожит все примеры объектов, которые вступают в коллизию с положением курсора мыши при нажатии левой кнопки мыши.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-7d42c0bc632b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_destroy.htm)

## position_empty

`position_empty(x, y)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, вступает ли данное положение в столкновение с каким-либо объектом при помощи действительной маски обнаружения столкновения в данном положении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check to see if a given position enters into collision with any instance with a valid collision mask at the given position.

`x` — The x position to check.

`y` — The y position to check.

</details>

**Особенности применения**

- Это проверит случайное положение где-то в комнате для столкновения, и если его нет, он создаст объектный пример obj_bomb.

[Карточка темы](../Темы/Movement_And_Collisions.md#p-3e5312a75d48) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_empty.htm)

## position_meeting

`position_meeting(x, y, obj)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить положение для столкновения с другой точкой объекта или со всеми точками объекта объекта. Когда вы используете это, вы проверяете одну точку в комнате для примера объекта или объекта. Проверку проводят в рамке, связывающей объект, или в маске образца объекта, если этот экземпляр объекта точно проверяется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |
| `obj` | `Id.TileMapElement,Asset.GMObject,Id.Instance,Constant.All,Array` | Обязательный | Объект (или идентификатор объекта, или ключевые слова "все" или "прочие") для проверки на столкновение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a position for a collision with another instance or all instances of an object. When you use this you are checking a single point in the room for an instance or an object. The check will be done against the bounding box of the instance or against the mask of the instance if that instance has precise collisions checked.

`x` — The x position to check.

`y` — The y position to check.

`obj` — The object (or instance id, or the keywords "all" or "other") to check for a collision with.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-23645d882a8a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_meeting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/position_meeting.htm)

## rectangle_in_circle

`rectangle_in_circle(sx1, sy1, sx2, sy2, x, y, rad)` → `Real`

**Статус** — Pure=`true`.

Эта функция проверяет прямоугольную зону, которую вы определяете, чтобы убедиться, что она либо не находится в момент столкновения, полностью в пределах пункта назначения, либо просто касается определенной зоны окружности. Если она не касается вообще функции, то она возвращается 0, если источник полностью находится в пределах пункта назначения, она возвращается 1 и если они просто перекрываются, то она возвращается 2.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sx1` | `Real` | Обязательный | Координаты x левой стороны исходного прямоугольника. |
| `sy1` | `Real` | Обязательный | Координаты y верхней стороны исходный прямоугольник. |
| `sx2` | `Real` | Обязательный | Координаты x правой стороны исходный прямоугольник. |
| `sy2` | `Real` | Обязательный | Координаты y нижней стороны исходный прямоугольник. |
| `x` | `Real` | Обязательный | Координаты x центра круга |
| `y` | `Real` | Обязательный | Координаты y центра круга. |
| `rad` | `Real` | Обязательный | Радиус вокруг центральной точки, в которой можно проверить на столкновение. |

Подсказка имён компилятора — `rectangle_in_circle(sx1,sy1,sx2,sy2,cx,cy,rad)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check a rectangular area that you define to see if it is either not in collision, completely within the destination bounds, or if it is simply touching, a defined circular area. If they are not touching at all the function will return 0, if the source is completely within the destination it will return 1, and if they are simply overlapping then it will return 2.

`sx1` — The x coordinate of the left side of the source rectangle.

`sy1` — The y coordinate of the top side of the source rectangle.

`sx2` — The x coordinate of the right side of the source rectangle.

`sy2` — The y coordinate of the bottom side of the source rectangle.

`x` — The x coordinate of the centre of the circle

`y` — The y coordinate of the centre of the circle.

`rad` — The radius around the center point in which to check for a collision.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-98b56989234e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_circle.htm)

## rectangle_in_rectangle

`rectangle_in_rectangle(sx1, sy1, sx2, sy2, dx1, dy1, dx2, dy2)` → `Real`

**Статус** — Pure=`true`.

Эта функция будет проверять две прямоугольные области, которые вы определяете, не находится ли исходный прямоугольник в момент столкновения, полностью внутри прямоугольников назначения или просто прикоснувшись к ним. Если они не касаются функции, то возвращают 0, если источник полностью находится в месте назначения, он возвращается 1 и если они просто перекрываются, то он возвращается 2.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sx1` | `Real` | Обязательный | Координаты x левой стороны исходного прямоугольника. |
| `sy1` | `Real` | Обязательный | Координаты y верхней стороны исходный прямоугольник. |
| `sx2` | `Real` | Обязательный | Координаты x правой стороны исходный прямоугольник. |
| `sy2` | `Real` | Обязательный | Координаты y нижней стороны исходный прямоугольник. |
| `dx1` | `Real` | Обязательный | Координаты x левой стороны прямоугольника назначения для проверки. |
| `dy1` | `Real` | Обязательный | Координаты y верхней стороны прямоугольника назначения для проверки. |
| `dx2` | `Real` | Обязательный | Координаты x правой стороны прямоугольника назначения для проверки. |
| `dy2` | `Real` | Обязательный | Координаты y нижней стороны прямоугольника назначения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check two rectangular areas that you define to see if the source rectangle is either not in collision, completely within the destination rectangles bounds, or if they are simply touching. If they are not touching at all the function will return 0, if the source is completely within the destination it will return 1, and if they are simply overlapping then it will return 2.

`sx1` — The x coordinate of the left side of the source rectangle.

`sy1` — The y coordinate of the top side of the source rectangle.

`sx2` — The x coordinate of the right side of the source rectangle.

`sy2` — The y coordinate of the bottom side of the source rectangle.

`dx1` — The x coordinate of the left side of the destination rectangle to check against.

`dy1` — The y coordinate of the top side of the destination rectangle to check against.

`dx2` — The x coordinate of the right side of the destination rectangle to check against.

`dy2` — The y coordinate of the bottom side of the destination rectangle to check against.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-911177afa311) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_rectangle.htm)

## rectangle_in_triangle

`rectangle_in_triangle(sx1, sy1, sx2, sy2, x1, y1, x2, y2, x3, y3)` → `Real`

**Статус** — Pure=`true`.

Эта функция проверяет прямоугольную зону, которая вы определяете, не находится ли она в момент столкновения, полностью в пределах пункта назначения или просто касается определенной зоны треугольной линии. Если она не касается вообще функции, то она возвращается 0, если источник полностью находится в пункте назначения, она возвращается 1 и если они просто перекрываются, то она возвращается 2.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sx1` | `Real` | Обязательный | Координаты x левой стороны исходного прямоугольника. |
| `sy1` | `Real` | Обязательный | Координаты y верхней стороны исходный прямоугольник. |
| `sx2` | `Real` | Обязательный | Координаты x правой стороны исходный прямоугольник. |
| `sy2` | `Real` | Обязательный | Координаты y нижней стороны исходный прямоугольник. |
| `x1` | `Real` | Обязательный | Координаты х первой стороны треугольника для проверки. |
| `y1` | `Real` | Обязательный | Координаты y первой стороны треугольника для проверки. |
| `x2` | `Real` | Обязательный | Координаты x второй стороны треугольника для проверки. |
| `y2` | `Real` | Обязательный | Координаты y второй стороны треугольника для проверки. |
| `x3` | `Real` | Обязательный | Координаты x третьей стороны треугольника для проверки. |
| `y3` | `Real` | Обязательный | Координаты y третьей стороны треугольника для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check a rectangular area that you define to see if it is either not in collision, completely within the destination bounds, or if it is simply touching, a defined triangular area. If they are not touching at all the function will return 0, if the source is completely within the destination it will return 1, and if they are simply overlapping then it will return 2.

`sx1` — The x coordinate of the left side of the source rectangle.

`sy1` — The y coordinate of the top side of the source rectangle.

`sx2` — The x coordinate of the right side of the source rectangle.

`sy2` — The y coordinate of the bottom side of the source rectangle.

`x1` — The x coordinate of the first side of the triangle to check.

`y1` — The y coordinate of the first side of the triangle to check.

`x2` — The x coordinate of the second side of the triangle to check.

`y2` — The y coordinate of the second side of the triangle to check.

`x3` — The x coordinate of the third side of the triangle to check.

`y3` — The y coordinate of the third side of the triangle to check.

</details>

[Карточка темы](../Темы/Movement_And_Collisions.md#p-baf5e9d474f4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_triangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Movement_And_Collisions/Collisions/rectangle_in_triangle.htm)
