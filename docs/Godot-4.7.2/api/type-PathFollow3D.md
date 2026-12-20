# PathFollow3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PathFollow3D.xml)

Точечный сэмплер для [Path3D](type-Path3D.md).

Этот узел берет свой родительский [Path3D](type-Path3D.md) и возвращает координаты точки внутри него, учитывая расстояние от первой вершины.
Это полезно для того, чтобы заставить другие узлы следовать по пути, без кодирования шаблона движения. Для этого узлы должны быть дочерними по отношению к этому узлу. Узлы-потомки затем будут двигаться соответственно при установке `progress` в этом узле.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-3f74c3424a9816"></a>

### `correct_posture(transform: Transform3D, rotation_mode: int) → Transform3D`

[path_3d.cpp, строка 376](../source/scene/5230e13f4663e5.html#f19)

Модификаторы `static`

Аргумент `rotation_mode` · Перечисление `PathFollow3D.RotationMode`

Исправьте `transform`. `rotation_mode` неявно указывает, как рассчитывается поза (вперед, вверх и вбок).

## Свойства

<a id="entry-cc3f0331ed28e9"></a>

### `cubic_interp`

Тип `bool` · Запись `set_cubic_interpolation` · Чтение `get_cubic_interpolation` · По умолчанию `true`

Если `true`, положение между двумя кэшированными точками интерполируется кубически, а в противном случае — линейно.
Точки вдоль [Curve3D](type-Curve3D.md) [Path3D](type-Path3D.md) предварительно вычисляются перед использованием для более быстрых вычислений. Затем точка с запрошенным смещением вычисляется путем интерполяции между двумя соседними кэшированными точками. Это может представлять проблему, если кривая делает резкие повороты, так как кэшированные точки могут недостаточно точно следовать кривой.
Есть два решения этой проблемы: либо увеличить количество кэшированных точек и увеличить потребление памяти, либо выполнить кубическую интерполяцию между двумя точками за счет (немного) более медленных вычислений.

<a id="entry-cd3641ddc26ca5"></a>

### `h_offset`

Тип `float` · Запись `set_h_offset` · Чтение `get_h_offset` · По умолчанию `0.0`

Смещение узла вдоль кривой.

<a id="entry-ace6e5dff057be"></a>

### `loop`

Тип `bool` · Запись `set_loop` · Чтение `has_loop` · По умолчанию `true`

Если `true`, любое смещение за пределами длины пути будет зацикливаться, а не останавливаться на концах. Используйте его для циклических путей.

<a id="entry-6fdd29d39570b7"></a>

### `progress`

Тип `float` · Запись `set_progress` · Чтение `get_progress` · По умолчанию `0.0`

Расстояние от первой вершины, измеренное в 3D-единицах вдоль пути. Изменение этого значения устанавливает положение этого узла в точке внутри пути.

<a id="entry-8ce1e203c3f02c"></a>

### `progress_ratio`

Тип `float` · Запись `set_progress_ratio` · Чтение `get_progress_ratio` · По умолчанию `0.0`

Расстояние от первой вершины, считая 0.0 первой вершиной, а 1.0 последней. Это просто другой способ выражения прогресса в пределах пути, поскольку предоставленный прогресс умножается внутренне на длину пути.
Его можно установить или получить, только если [PathFollow3D](type-PathFollow3D.md) является дочерним элементом [Path3D](type-Path3D.md), который является частью дерева сцены, и что этот [Path3D](type-Path3D.md) имеет [Curve3D](type-Curve3D.md) с ненулевой длиной. В противном случае попытка установить это поле выведет ошибку, а получение этого поля вернет `0.0`.

<a id="entry-2ff019825d6f8d"></a>

### `rotation_mode`

Тип `int` · Запись `set_rotation_mode` · Чтение `get_rotation_mode` · Перечисление `PathFollow3D.RotationMode` · По умолчанию `3`

Разрешает или запрещает вращение по одной или нескольким осям в зависимости от используемых констант `RotationMode`.

<a id="entry-265ebb5e61650a"></a>

### `tilt_enabled`

Тип `bool` · Запись `set_tilt_enabled` · Чтение `is_tilt_enabled` · По умолчанию `true`

Если `true`, свойство наклона [Curve3D](type-Curve3D.md) вступает в силу.

<a id="entry-f10362db8362c8"></a>

### `use_model_front`

Тип `bool` · Запись `set_use_model_front` · Чтение `is_using_model_front` · По умолчанию `false`

Если `true`, узел перемещается по траектории перемещения с ориентацией оси +Z вперед. См. также `Vector3.FORWARD` и `Vector3.MODEL_FRONT`.

<a id="entry-503fcf9134dab5"></a>

### `v_offset`

Тип `float` · Запись `set_v_offset` · Чтение `get_v_offset` · По умолчанию `0.0`

Смещение узла перпендикулярно кривой.

## Константы и перечисления

<a id="entry-12481add4897fd"></a>

### `ROTATION_NONE`

Значение `0` · Перечисление `RotationMode`

Запрещает PathFollow3D вращаться.

<a id="entry-6f2139a8453e37"></a>

### `ROTATION_Y`

Значение `1` · Перечисление `RotationMode`

Позволяет PathFollow3D вращаться только по оси Y.

<a id="entry-01b295ac4fe528"></a>

### `ROTATION_XY`

Значение `2` · Перечисление `RotationMode`

Позволяет PathFollow3D вращаться по осям X и Y.

<a id="entry-13a28d1940719d"></a>

### `ROTATION_XYZ`

Значение `3` · Перечисление `RotationMode`

Позволяет PathFollow3D вращаться вокруг любой оси.

<a id="entry-511da8fdae295b"></a>

### `ROTATION_ORIENTED`

Значение `4` · Перечисление `RotationMode`

Использует информацию о векторе вверх в [Curve3D](type-Curve3D.md) для обеспечения ориентации. Этот режим вращения требует, чтобы свойство `Curve3D.up_vector_enabled` [Path3D](type-Path3D.md) было установлено в `true`.

## Дополнительные методы в дампе Windows

<a id="entry-946f859aa9c4c1"></a>

### `set_progress(progress: float) → void`

[path_3d.cpp, строка 454](../source/scene/5230e13f4663e5.html#f21)

Записывает значение свойства `progress`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bddcce8434a8aa"></a>

### `get_progress() → float`

[path_3d.cpp, строка 503](../source/scene/5230e13f4663e5.html#f26)

Возвращает значение свойства `progress`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b6e23ece8e4151"></a>

### `set_h_offset(h_offset: float) → void`

[path_3d.cpp, строка 479](../source/scene/5230e13f4663e5.html#f22)

Записывает значение свойства `h_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2527316113fb9f"></a>

### `get_h_offset() → float`

[path_3d.cpp, строка 487](../source/scene/5230e13f4663e5.html#f23)

Возвращает значение свойства `h_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d4784aea7617a1"></a>

### `set_v_offset(v_offset: float) → void`

[path_3d.cpp, строка 491](../source/scene/5230e13f4663e5.html#f24)

Записывает значение свойства `v_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5efc3dac196056"></a>

### `get_v_offset() → float`

[path_3d.cpp, строка 499](../source/scene/5230e13f4663e5.html#f25)

Возвращает значение свойства `v_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1f06d00ac80e7d"></a>

### `set_progress_ratio(ratio: float) → void`

[path_3d.cpp, строка 507](../source/scene/5230e13f4663e5.html#f27)

Записывает значение свойства `progress_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-18eb80cd69cb95"></a>

### `get_progress_ratio() → float`

[path_3d.cpp, строка 514](../source/scene/5230e13f4663e5.html#f28)

Возвращает значение свойства `progress_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-88fe2e331fcfa1"></a>

### `set_rotation_mode(rotation_mode: enum::PathFollow3D.RotationMode) → void`

[path_3d.cpp, строка 522](../source/scene/5230e13f4663e5.html#f29)

Записывает значение свойства `rotation_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-744dc1f18ef95f"></a>

### `get_rotation_mode() → enum::PathFollow3D.RotationMode`

[path_3d.cpp, строка 532](../source/scene/5230e13f4663e5.html#f30)

Возвращает значение свойства `rotation_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06f8a72956817a"></a>

### `set_cubic_interpolation(enabled: bool) → void`

Записывает значение свойства `cubic_interp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d0690719e79589"></a>

### `get_cubic_interpolation() → bool`

Возвращает значение свойства `cubic_interp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9057a67a430cc7"></a>

### `set_use_model_front(enabled: bool) → void`

[path_3d.cpp, строка 536](../source/scene/5230e13f4663e5.html#f31)

Записывает значение свойства `use_model_front`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-93ce93dec54d9d"></a>

### `is_using_model_front() → bool`

[path_3d.cpp, строка 544](../source/scene/5230e13f4663e5.html#f32)

Возвращает значение свойства `use_model_front`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf3621be6ea138"></a>

### `set_loop(loop: bool) → void`

[path_3d.cpp, строка 548](../source/scene/5230e13f4663e5.html#f33)

Записывает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e30f3d5a154846"></a>

### `has_loop() → bool`

[path_3d.cpp, строка 556](../source/scene/5230e13f4663e5.html#f34)

Возвращает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bd85af15f7d01c"></a>

### `set_tilt_enabled(enabled: bool) → void`

[path_3d.cpp, строка 560](../source/scene/5230e13f4663e5.html#f35)

Записывает значение свойства `tilt_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e4b4055790a1c"></a>

### `is_tilt_enabled() → bool`

[path_3d.cpp, строка 568](../source/scene/5230e13f4663e5.html#f36)

Возвращает значение свойства `tilt_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/path_3d.cpp](../source/scene/5230e13f4663e5.html)
