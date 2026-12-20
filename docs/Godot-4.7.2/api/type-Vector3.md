# Vector3

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Vector3.xml)

Трехмерный вектор, использующий координаты с плавающей точкой.

Структура из 3 элементов, которая может использоваться для представления 3D-координат или любого другого триплета числовых значений.
Она использует координаты с плавающей точкой. По умолчанию эти значения с плавающей точкой используют 32-битную точность, в отличие от [float](type-float.md), который всегда 64-битный. Если требуется двойная точность, скомпилируйте движок с опцией `precision=double`.
См. [Vector3i](type-Vector3i.md) для его целочисленного аналога.
**Примечание:** В логическом контексте Vector3 будет оцениваться как `false`, если он равен `Vector3(0, 0, 0)`. В противном случае Vector3 всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)
- [Advanced vector math](../manual/tutorials/math/vectors_advanced.html)
- [3Blue1Brown Essence of Linear Algebra](https://www.youtube.com/playlist?list=PLZHQObOWTQDPD3MizzM2xVFitgF8hE_ab)
- [Matrix Transform Demo](https://godotengine.org/asset-library/asset/2787)
- [All 3D Demos](https://github.com/godotengine/godot-demo-projects/tree/master/3d)

## Методы

<a id="entry-376d9b5d668ea9"></a>

### `abs() → Vector3`

[vector3.h, строка 256](../source/core/b3df00fbd07d5a.html#f16)

Модификаторы `const`

Возвращает новый вектор в котором все компоненты будут абсолютными значениями (т.е положительными).

<a id="entry-b860f7c624e2d3"></a>

### `angle_to(to: Vector3) → float`

[vector3.h, строка 358](../source/core/b3df00fbd07d5a.html#f32)

Модификаторы `const`

Возвращает беззнаковый минимальный угол к заданному вектору в радианах.

<a id="entry-2bc2ea2f7b8552"></a>

### `bezier_derivative(control_1: Vector3, control_2: Vector3, end: Vector3, t: float) → Vector3`

[vector3.h, строка 330](../source/core/b3df00fbd07d5a.html#f26)

Модификаторы `const`

Возвращает производную по заданному `t` на [кривой Безье](https://en.wikipedia.org/wiki/B%C3%A9zier_curve), определенной этим вектором и заданными точками `control_1`, `control_2` и `end`.

<a id="entry-a112547de37079"></a>

### `bezier_interpolate(control_1: Vector3, control_2: Vector3, end: Vector3, t: float) → Vector3`

[vector3.h, строка 322](../source/core/b3df00fbd07d5a.html#f25)

Модификаторы `const`

Возвращает точку с заданным `t` на [кривой Безье](https://en.wikipedia.org/wiki/B%C3%A9zier_curve), определенной этим вектором и заданными точками `control_1`, `control_2` и `end`.

<a id="entry-9d189464f79fa3"></a>

### `bounce(n: Vector3) → Vector3`

[vector3.h, строка 595](../source/core/b3df00fbd07d5a.html#f86)

Модификаторы `const`

Возвращает вектор, "отскочивший" от плоскости, определенной заданной нормалью `n`.
**Примечание:** `bounce` выполняет операцию, которую большинство движков и фреймворков называют `reflect()`.

<a id="entry-d4390b145f924e"></a>

### `ceil() → Vector3`

[vector3.h, строка 268](../source/core/b3df00fbd07d5a.html#f19)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены в большую сторону (в сторону положительной бесконечности).

<a id="entry-3d89c6a946e44f"></a>

### `clamp(min: Vector3, max: Vector3) → Vector3`

[vector3.h, строка 109](../source/core/b3df00fbd07d5a.html#f9)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-9d3767f876c378"></a>

### `clampf(min: float, max: float) → Vector3`

[vector3.h, строка 116](../source/core/b3df00fbd07d5a.html#f10)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-7fdc02c20272a5"></a>

### `cross(with: Vector3) → Vector3`

[vector3.h, строка 243](../source/core/b3df00fbd07d5a.html#f14)

Модификаторы `const`

Возвращает векторное произведение этого вектора и `with`.
Это возвращает вектор, перпендикулярный как этому, так и `with`, который будет нормальным вектором плоскости, определенной двумя векторами. Поскольку есть два таких вектора в противоположных направлениях, этот метод возвращает вектор, определенный правой системой координат. Если два вектора параллельны, это возвращает пустой вектор, что делает его полезным для проверки параллельности двух векторов.

<a id="entry-a2f5592289ede1"></a>

### `cubic_interpolate(b: Vector3, pre_a: Vector3, post_b: Vector3, weight: float) → Vector3`

[vector3.h, строка 306](../source/core/b3df00fbd07d5a.html#f23)

Модификаторы `const`

Выполняет кубическую интерполяцию между этим вектором и `b`, используя `pre_a` и `post_b` в качестве дескрипторов, и возвращает результат в позиции `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции.

<a id="entry-0451253ec9e9ee"></a>

### `cubic_interpolate_in_time(b: Vector3, pre_a: Vector3, post_b: Vector3, weight: float, b_t: float, pre_a_t: float, post_b_t: float) → Vector3`

[vector3.h, строка 314](../source/core/b3df00fbd07d5a.html#f24)

Модификаторы `const`

Выполняет кубическую интерполяцию между этим вектором и `b`, используя `pre_a` и `post_b` в качестве дескрипторов, и возвращает результат в позиции `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции. 
Он может выполнять более плавную интерполяцию, чем `cubic_interpolate` по значениям времени.

<a id="entry-f2b56044ca0452"></a>

### `direction_to(to: Vector3) → Vector3`

[vector3.h, строка 369](../source/core/b3df00fbd07d5a.html#f34)

Модификаторы `const`

Возвращает нормализованный вектор, указывающий из этого вектора на `to`. Это эквивалентно использованию `(b - a).normalized()`.

<a id="entry-2ee86703257fb0"></a>

### `distance_squared_to(to: Vector3) → float`

[vector3.h, строка 342](../source/core/b3df00fbd07d5a.html#f28)

Модификаторы `const`

Возвращает квадрат [евклидова расстояния](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.
Этот метод работает быстрее, чем `distance_to`, поэтому предпочитайте его, если вам нужно сравнить векторы или вам нужен квадрат расстояния для какой-либо формулы.

<a id="entry-f12c656e9b1376"></a>

### `distance_to(to: Vector3) → float`

[vector3.h, строка 338](../source/core/b3df00fbd07d5a.html#f27)

Модификаторы `const`

Возвращает [евклидово расстояние](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.

<a id="entry-38ab2c6a503511"></a>

### `dot(with: Vector3) → float`

[vector3.h, строка 252](../source/core/b3df00fbd07d5a.html#f15)

Модификаторы `const`

Возвращает скалярное произведение этого вектора и `with`. Это можно использовать для сравнения угла между двумя векторами. Например, это можно использовать для определения того, смотрит ли враг на игрока.
Скалярное произведение будет равно `0` для прямого угла (90 градусов), больше 0 для углов уже 90 градусов и меньше 0 для углов шире 90 градусов.
При использовании единичных (нормализованных) векторов результат всегда будет между `-1.0` (угол 180 градусов), когда векторы смотрят в противоположных направлениях, и `1.0` (угол 0 градусов), когда векторы выровнены.
**Примечание:** `a.dot(b)` эквивалентно `b.dot(a)`.

<a id="entry-a8b6eaeb7a3c72"></a>

### `floor() → Vector3`

[vector3.h, строка 264](../source/core/b3df00fbd07d5a.html#f18)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены в меньшую сторону (в сторону отрицательной бесконечности).

<a id="entry-2668a3a1df2b36"></a>

### `inverse() → Vector3`

[vector3.h, строка 579](../source/core/b3df00fbd07d5a.html#f83)

Модификаторы `const`

Возвращает обратный вектор. Это то же самое, что `Vector3(1.0 / v.x, 1.0 / v.y, 1.0 / v.z)`.

<a id="entry-e740e86d2d6b95"></a>

### `is_equal_approx(to: Vector3) → bool`

[vector3.cpp, строка 141](../source/core/39b8b9b5021677.html#f13)

Модификаторы `const`

Возвращает `true`, если этот вектор и `to` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[vector3.cpp, строка 153](../source/core/39b8b9b5021677.html#f16)

Модификаторы `const`

Возвращает `true`, если этот вектор конечен, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-cd7bce61a93cf2"></a>

### `is_normalized() → bool`

[vector3.h, строка 574](../source/core/b3df00fbd07d5a.html#f82)

Модификаторы `const`

Возвращает `true`, если вектор нормализован, т.е. его длина приблизительно равна 1.

<a id="entry-f81646a9063052"></a>

### `is_zero_approx() → bool`

[vector3.cpp, строка 149](../source/core/39b8b9b5021677.html#f15)

Модификаторы `const`

Возвращает `true`, если значения этого вектора приблизительно равны нулю, выполняя `@GlobalScope.is_zero_approx` для каждого компонента. 
Этот метод быстрее, чем использование `is_equal_approx` с одним значением в качестве нулевого вектора.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[vector3.h, строка 532](../source/core/b3df00fbd07d5a.html#f78)

Модификаторы `const` · keywords `size`

Возвращает длину (величину) данного вектора.

<a id="entry-e3e948d1f7bb9a"></a>

### `length_squared() → float`

[vector3.h, строка 540](../source/core/b3df00fbd07d5a.html#f79)

Модификаторы `const`

Возвращает длину данного вектора в квадрате.
Этот метод выполняется быстрее, чем `length`, поэтому он предпочтительнее если вам нужно сравнить векторы или нужно расстояние в квадрате для какой-либо формулы.

<a id="entry-993c379d45f8d7"></a>

### `lerp(to: Vector3, weight: float) → Vector3`

[vector3.h, строка 276](../source/core/b3df00fbd07d5a.html#f21)

Модификаторы `const` · keywords `interpolate`

Возвращает результат линейной интерполяции между данным вектором и `to` на величину `weight`. `weight` находится в диапазоне от `0.0` до `1.0`, что представляет собой величину интерполяции.

<a id="entry-d9ceb662b5ca2d"></a>

### `limit_length(length: float = 1.0) → Vector3`

[vector3.cpp, строка 72](../source/core/39b8b9b5021677.html#f6)

Модификаторы `const` · keywords `clamp, saturate, truncate`

Возвращает вектор с максимальной длиной, ограничивая его длину до `length`. Если вектор не конечен, результат не определен.

<a id="entry-ed47bb02f7423b"></a>

### `max(with: Vector3) → Vector3`

[vector3.h, строка 101](../source/core/b3df00fbd07d5a.html#f7)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector3(maxf(x, with.x), maxf(y, with.y), maxf(z, with.z))`.

<a id="entry-e5ce25c447a7c1"></a>

### `max_axis_index() → int`

[vector3.h, строка 89](../source/core/b3df00fbd07d5a.html#f4)

Модификаторы `const`

Возвращает ось наибольшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_X`.

<a id="entry-f2710f104a8d61"></a>

### `maxf(with: float) → Vector3`

[vector3.h, строка 105](../source/core/b3df00fbd07d5a.html#f8)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector3(maxf(x, with), maxf(y, with), maxf(z, with))`.

<a id="entry-3cbe4c403e56bc"></a>

### `min(with: Vector3) → Vector3`

[vector3.h, строка 93](../source/core/b3df00fbd07d5a.html#f5)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентный `Vector3(minf(x, with.x), minf(y, with.y), minf(z, with.z))`.

<a id="entry-9f9fe094468f7b"></a>

### `min_axis_index() → int`

[vector3.h, строка 85](../source/core/b3df00fbd07d5a.html#f3)

Модификаторы `const`

Возвращает ось наименьшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_Z`.

<a id="entry-838417e7850e71"></a>

### `minf(with: float) → Vector3`

[vector3.h, строка 97](../source/core/b3df00fbd07d5a.html#f6)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector3(minf(x, with), minf(y, with), minf(z, with))`.

<a id="entry-98de3222f9381a"></a>

### `move_toward(to: Vector3, delta: float) → Vector3`

[vector3.cpp, строка 83](../source/core/39b8b9b5021677.html#f7)

Модификаторы `const`

Возвращает новый вектор, смещенный к `to` на фиксированную величину `delta`. Не выйдет за пределы конечного значения.

<a id="entry-8ef1a48cebaf1f"></a>

### `normalized() → Vector3`

[vector3.h, строка 568](../source/core/b3df00fbd07d5a.html#f81)

Модификаторы `const`

Возвращает результат масштабирования вектора до единичной длины. Эквивалентно `v / v.length()`. Возвращает `(0, 0, 0)`, если `v.length() == 0`. См. также `is_normalized`.
**Примечание:** Эта функция может возвращать неверные значения, если длина входного вектора близка к нулю.

<a id="entry-40c107a7b3e74c"></a>

### `octahedron_decode(uv: Vector2) → Vector3`

[vector3.cpp, строка 106](../source/core/39b8b9b5021677.html#f9)

Модификаторы `static`

Возвращает [Vector3](type-Vector3.md) из октаэдрически сжатой формы, созданной с помощью `octahedron_encode` (сохраненной как [Vector2](type-Vector2.md)).

<a id="entry-cd008a36464252"></a>

### `octahedron_encode() → Vector2`

[vector3.cpp, строка 90](../source/core/39b8b9b5021677.html#f8)

Модификаторы `const`

Возвращает октаэдрически закодированную (oct32) форму этого [Vector3](type-Vector3.md) как [Vector2](type-Vector2.md). Поскольку [Vector2](type-Vector2.md) занимает на 1/3 меньше памяти по сравнению с [Vector3](type-Vector3.md), эта форма сжатия может использоваться для передачи большего количества `normalized` [Vector3](type-Vector3.md) без увеличения требований к хранению или памяти. См. также `octahedron_decode`.
**Примечание:** `octahedron_encode` может использоваться только для `normalized` векторов. `octahedron_encode` *не* проверяет, нормализован ли этот [Vector3](type-Vector3.md), и вернет значение, которое не распаковывается до исходного значения, если [Vector3](type-Vector3.md) не нормализован.
**Примечание:** Октаэдрическое сжатие *с потерями*, хотя визуальные различия редко заметны в реальных сценариях.

<a id="entry-86393de548b16e"></a>

### `outer(with: Vector3) → Basis`

[vector3.cpp, строка 133](../source/core/39b8b9b5021677.html#f12)

Модификаторы `const`

Возвращает внешний продукт с `with`.

<a id="entry-caa9b9a19b12e9"></a>

### `posmod(mod: float) → Vector3`

[vector3.h, строка 346](../source/core/b3df00fbd07d5a.html#f29)

Модификаторы `const`

Возвращает вектор, состоящий из `@GlobalScope.fposmod` компонентов этого вектора и `mod`.

<a id="entry-88acd073f0787f"></a>

### `posmodv(modv: Vector3) → Vector3`

[vector3.h, строка 350](../source/core/b3df00fbd07d5a.html#f30)

Модификаторы `const`

Возвращает вектор, состоящий из `@GlobalScope.fposmod` компонентов этого вектора и компонентов `modv`.

<a id="entry-084cb67553ca00"></a>

### `project(b: Vector3) → Vector3`

[vector3.h, строка 354](../source/core/b3df00fbd07d5a.html#f31)

Модификаторы `const`

Возвращает новый вектор, полученный в результате проецирования этого вектора на заданный вектор `b`. Результирующий новый вектор параллелен `b`. См. также `slide`.
**Примечание:** Если вектор `b` является нулевым вектором, компоненты результирующего нового вектора будут `@GDScript.NAN`.

<a id="entry-4cb5383ab2bf6b"></a>

### `reflect(n: Vector3) → Vector3`

[vector3.h, строка 599](../source/core/b3df00fbd07d5a.html#f87)

Модификаторы `const`

Возвращает результат отражения вектора через плоскость, определенную заданным вектором нормали `n`.
**Примечание:** `reflect` отличается от того, что другие движки и фреймворки называют `reflect()`. В других движках `reflect()` возвращает результат вектора, отраженного заданной плоскостью. Таким образом, отражение проходит через заданную нормаль. В то время как в Godot отражение проходит через плоскость и может рассматриваться как отскок от нормали. См. также `bounce`, который делает то, что большинство движков называют `reflect()`.

<a id="entry-3767eae412e4a6"></a>

### `rotated(axis: Vector3, angle: float) → Vector3`

[vector3.cpp, строка 42](../source/core/39b8b9b5021677.html#f1)

Модификаторы `const`

Возвращает результат вращения этого вектора вокруг заданной оси на `angle` (в радианах). Ось должна быть нормализованным вектором. См. также `@GlobalScope.deg_to_rad`.

<a id="entry-4735a070c823f6"></a>

### `round() → Vector3`

[vector3.h, строка 272](../source/core/b3df00fbd07d5a.html#f20)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены до ближайшего целого числа, а половинные значения округлены от нуля.

<a id="entry-babc40a8b5fdbd"></a>

### `sign() → Vector3`

[vector3.h, строка 260](../source/core/b3df00fbd07d5a.html#f17)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент установлен на `1.0`, если он положительный, `-1.0`, если он отрицательный, и `0.0`, если он равен нулю. Результат идентичен вызову `@GlobalScope.sign` для каждого компонента.

<a id="entry-1a6dcd0ae5e1a9"></a>

### `signed_angle_to(to: Vector3, axis: Vector3) → float`

[vector3.h, строка 362](../source/core/b3df00fbd07d5a.html#f33)

Модификаторы `const`

Возвращает знаковый угол к заданному вектору в радианах. Знак угла положительный в направлении против часовой стрелки и отрицательный в направлении по часовой стрелке, если смотреть со стороны, указанной `axis`.

<a id="entry-07198f7f7cb9ea"></a>

### `slerp(to: Vector3, weight: float) → Vector3`

[vector3.h, строка 284](../source/core/b3df00fbd07d5a.html#f22)

Модификаторы `const` · keywords `interpolate`

Возвращает результат сферической линейной интерполяции между этим вектором и `to` на величину `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции.
Этот метод также обрабатывает интерполяцию длин, если входные векторы имеют разную длину. Для особого случая, когда один или оба входных вектора имеют нулевую длину, этот метод ведет себя как `lerp`.

<a id="entry-8dd2a94af52638"></a>

### `slide(n: Vector3) → Vector3`

[vector3.h, строка 588](../source/core/b3df00fbd07d5a.html#f85)

Модификаторы `const`

Возвращает новый вектор, полученный в результате скольжения этого вектора по плоскости с нормалью `n`. Результирующий новый вектор перпендикулярен `n` и эквивалентен этому вектору за вычетом его проекции на `n`. См. также `project`.
**Примечание:** Вектор `n` должен быть нормализован. См. также `normalized`.

<a id="entry-5c76a46f89e321"></a>

### `snapped(step: Vector3) → Vector3`

[vector3.cpp, строка 54](../source/core/39b8b9b5021677.html#f3)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному соответствующего компонента в `step`. Это также можно использовать для округления компонентов до произвольного числа десятичных знаков.

<a id="entry-c802939092810a"></a>

### `snappedf(step: float) → Vector3`

[vector3.cpp, строка 66](../source/core/39b8b9b5021677.html#f5)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному `step`. Это также можно использовать для округления компонентов до произвольного числа десятичных знаков.

## Конструкторы

<a id="entry-9974a22d4ac5eb"></a>

### `Vector3() → Vector3`

[vector3.h, строка 224](../source/core/b3df00fbd07d5a.html#f12) · [vector3.h, строка 226](../source/core/b3df00fbd07d5a.html#f13) · [Vector3.cs, строка 916](../source/modules/c864bf75c9b550.html#f48)

Создает инициализированный по умолчанию [Vector3](type-Vector3.md), где все компоненты установлены в `0`.

<a id="entry-b5d6f34a222987"></a>

### `Vector3(from: Vector3) → Vector3`

[vector3.h, строка 224](../source/core/b3df00fbd07d5a.html#f12) · [vector3.h, строка 226](../source/core/b3df00fbd07d5a.html#f13) · [Vector3.cs, строка 916](../source/modules/c864bf75c9b550.html#f48)

Создает [Vector3](type-Vector3.md) как копию заданного [Vector3](type-Vector3.md).

<a id="entry-43a520482dd8a3"></a>

### `Vector3(from: Vector3i) → Vector3`

[vector3.h, строка 224](../source/core/b3df00fbd07d5a.html#f12) · [vector3.h, строка 226](../source/core/b3df00fbd07d5a.html#f13) · [Vector3.cs, строка 916](../source/modules/c864bf75c9b550.html#f48)

Создает новый [Vector3](type-Vector3.md) из [Vector3i](type-Vector3i.md).

<a id="entry-59ede47f1dc517"></a>

### `Vector3(x: float, y: float, z: float) → Vector3`

[vector3.h, строка 224](../source/core/b3df00fbd07d5a.html#f12) · [vector3.h, строка 226](../source/core/b3df00fbd07d5a.html#f13) · [Vector3.cs, строка 916](../source/modules/c864bf75c9b550.html#f48)

Возвращает [Vector3](type-Vector3.md) с заданными компонентами.

## Операторы

<a id="entry-4a562d62ff6f0f"></a>

### `operator !=(right: Vector3) → bool`

Возвращает `true`, если векторы не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-1346f9a90029d8"></a>

### `operator *(right: Basis) → Vector3`

Обратно преобразует (умножает) [Vector3](type-Vector3.md) на заданную матрицу [Basis](type-Basis.md), предполагая, что базис ортонормальный (т. е. поворот/отражение хороши, масштабирование/перекос — нет).
`vector * basis` эквивалентно `basis.transposed() * vector`. См. `Basis.transposed`.
Для преобразования обратным образом не ортонормального базиса (например, с масштабированием) вместо этого можно использовать `basis.inverse() * vector`. См. `Basis.inverse`.

<a id="entry-de85f0c42a7d0a"></a>

### `operator *(right: Quaternion) → Vector3`

Обратно преобразует (умножает) [Vector3](type-Vector3.md) на заданный [Quaternion](type-Quaternion.md).
`vector * quaternion` эквивалентно `quaternion.inverse() * vector`. См. `Quaternion.inverse`.

<a id="entry-4660c168175d3b"></a>

### `operator *(right: Transform3D) → Vector3`

Обратно преобразует (умножает) [Vector3](type-Vector3.md) на заданную матрицу преобразования [Transform3D](type-Transform3D.md), предполагая, что базис преобразования ортонормален (т. е. поворот/отражение хороши, масштабирование/перекос — нет).
`vector * transform` эквивалентно `transform.inverse() * vector`. См. `Transform3D.inverse`.
Для преобразования с помощью обратного аффинного преобразования (например, с масштабированием) вместо него можно использовать `transform.affine_inverse() * vector`. См. `Transform3D.affine_inverse`.

<a id="entry-44578dfd0dafb8"></a>

### `operator *(right: Vector3) → Vector3`

Умножает каждый компонент [Vector3](type-Vector3.md) на компоненты заданного [Vector3](type-Vector3.md).


```
print(Vector3(10, 20, 30) * Vector3(3, 4, 5)) # Выводит (30.0, 80.0, 150.0)
```

<a id="entry-039475cc5ddcbe"></a>

### `operator *(right: float) → Vector3`

Умножает каждый компонент [Vector3](type-Vector3.md) на заданное [float](type-float.md).

<a id="entry-8645c6785e230d"></a>

### `operator *(right: int) → Vector3`

Умножает каждый компонент [Vector3](type-Vector3.md) на заданное [int](type-int.md).

<a id="entry-bc510bb8715903"></a>

### `operator +(right: Vector3) → Vector3`

Добавляет каждый компонент [Vector3](type-Vector3.md) к компонентам заданного [Vector3](type-Vector3.md).


```
print(Vector3(10, 20, 30) + Vector3(3, 4, 5)) # Prints (13.0, 24.0, 35.0)
```

<a id="entry-308150b2dd7ba3"></a>

### `operator -(right: Vector3) → Vector3`

Вычитает каждый компонент [Vector3](type-Vector3.md) из компонентов заданного [Vector3](type-Vector3.md).


```
print(Vector3(10, 20, 30) - Vector3(3, 4, 5)) # Prints (7.0, 16.0, 25.0)
```

<a id="entry-e2098a82ac28aa"></a>

### `operator /(right: Vector3) → Vector3`

Делит каждый компонент [Vector3](type-Vector3.md) на компоненты заданного [Vector3](type-Vector3.md).


```
print(Vector3(10, 20, 30) / Vector3(2, 5, 3)) # Prints (5.0, 4.0, 10.0)
```

<a id="entry-f6e77b75ea5c0d"></a>

### `operator /(right: float) → Vector3`

Делит каждый компонент [Vector3](type-Vector3.md) на заданное [float](type-float.md).

<a id="entry-2c51167bcece3a"></a>

### `operator /(right: int) → Vector3`

Делит каждый компонент [Vector3](type-Vector3.md) на заданное [int](type-int.md).

<a id="entry-61f3d919ca2538"></a>

### `operator <(right: Vector3) → bool`

Сравнивает два вектора [Vector3](type-Vector3.md), сначала проверяя, меньше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-b425fbc903c7b5"></a>

### `operator <=(right: Vector3) → bool`

Сравнивает два вектора [Vector3](type-Vector3.md), сначала проверяя, меньше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-5aa02cf146bb22"></a>

### `operator ==(right: Vector3) → bool`

Возвращает `true`, если векторы точно равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-432ed85de82d9d"></a>

### `operator >(right: Vector3) → bool`

Сравнивает два вектора [Vector3](type-Vector3.md), сначала проверяя, больше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-549e83ce7b67e7"></a>

### `operator >=(right: Vector3) → bool`

Сравнивает два вектора [Vector3](type-Vector3.md), сначала проверяя, больше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-803c4327690227"></a>

### `operator [](index: int) → float`

Доступ к компонентам вектора осуществляется с помощью их `index`. `v[0]` эквивалентно `v.x`, `v[1]` эквивалентно `v.y`, а `v[2]` эквивалентно `v.z`.

<a id="entry-0979e5981ccec5"></a>

### `operator unary+() → Vector3`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-68af8351d8257d"></a>

### `operator unary-() → Vector3`

Возвращает отрицательное значение [Vector3](type-Vector3.md). Это то же самое, что и запись `Vector3(-v.x, -v.y, -v.z)`. Эта операция меняет направление вектора, сохраняя ту же величину. С плавающей точкой число ноль может быть как положительным, так и отрицательным.

## Свойства

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `float` · По умолчанию `0.0`

X компонент вектора. Может быть доступен через индекс `[0]`.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `float` · По умолчанию `0.0`

Y компонент вектора. Может быть доступен через индекс `[1]`.

<a id="entry-6b59cbd3bf72d9"></a>

### `z`

Тип `float` · По умолчанию `0.0`

Z компонент вектора. Также может быть доступен по индексу `[2]`.

## Константы и перечисления

<a id="entry-6d3982b53367e1"></a>

### `AXIS_X`

Значение `0` · Перечисление `Axis`

Перечисленное значение для оси X. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-d6b235f48e05bc"></a>

### `AXIS_Y`

Значение `1` · Перечисление `Axis`

Перечисленное значение для оси Y. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-f68c8f7c77bb29"></a>

### `AXIS_Z`

Значение `2` · Перечисление `Axis`

Перечисленное значение для оси Z. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-8f4882e88ea3e5"></a>

### `ZERO`

Значение `Vector3(0, 0, 0)`

Нулевой вектор — вектор у которого все координаты равны `0`.

<a id="entry-4ef0f4d3e70e00"></a>

### `ONE`

Значение `Vector3(1, 1, 1)`

Вектор-единица — вектор у которого все координаты равны `1`.

<a id="entry-1a104678ae0ffb"></a>

### `INF`

Значение `Vector3(inf, inf, inf)`

Вектор бесконечности, вектор, все компоненты которого установлены в `@GDScript.INF`.

<a id="entry-16c5413b077c36"></a>

### `LEFT`

Значение `Vector3(-1, 0, 0)`

Левый единичный вектор. Представляет локальное направление налево и глобальное направление запад.

<a id="entry-850826d52c74bd"></a>

### `RIGHT`

Значение `Vector3(1, 0, 0)`

Правый единичный вектор. Представляет локальное направление вправо и глобальное направление на восток.

<a id="entry-b2212013823f56"></a>

### `UP`

Значение `Vector3(0, 1, 0)`

Верхний единичный вектор.

<a id="entry-4046a06efc83c8"></a>

### `DOWN`

Значение `Vector3(0, -1, 0)`

Нижний единичный вектор.

<a id="entry-a189050c563854"></a>

### `FORWARD`

Значение `Vector3(0, 0, -1)`

Прямой единичный вектор. Представляет локальное направление вперед и глобальное направление на север. Помните, что прямое направление для источников света, камер и т. д. отличается от 3D-ресурсов, таких как персонажи, которые по соглашению обращены лицом к камере. Используйте `Vector3.MODEL_FRONT` и подобные константы при работе в пространстве 3D-ресурсов.

<a id="entry-027ed07579ac9e"></a>

### `BACK`

Значение `Vector3(0, 0, 1)`

Вектор единицы назад. Представляет локальное направление назад и глобальное направление юг.

<a id="entry-727f8d816d9ecc"></a>

### `MODEL_LEFT`

Значение `Vector3(1, 0, 0)`

Единичный вектор, направленный в левую сторону импортированных 3D-ресурсов.

<a id="entry-f9ba685d71fc8a"></a>

### `MODEL_RIGHT`

Значение `Vector3(-1, 0, 0)`

Единичный вектор, направленный в правую сторону импортированных 3D-ресурсов.

<a id="entry-4d3477c2b5101b"></a>

### `MODEL_TOP`

Значение `Vector3(0, 1, 0)`

Единичный вектор, направленный к верхней стороне (up) импортированных 3D-ресурсов.

<a id="entry-182f5ac1e4c339"></a>

### `MODEL_BOTTOM`

Значение `Vector3(0, -1, 0)`

Единичный вектор, направленный к нижней стороне (down) импортированных 3D-ресурсов.

<a id="entry-b5430f61f2ce89"></a>

### `MODEL_FRONT`

Значение `Vector3(0, 0, 1)`

Единичный вектор, направленный к передней стороне (лицом вперед) импортированных 3D-ресурсов.

<a id="entry-fee1edfda8f903"></a>

### `MODEL_REAR`

Значение `Vector3(0, 0, -1)`

Единичный вектор, направленный к задней стороне (back) импортированных 3D-ресурсов.

## Реализация в исходниках

- [core/math/vector3.cpp](../source/core/39b8b9b5021677.html)
- [core/math/vector3.h](../source/core/b3df00fbd07d5a.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `float`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Vector3 == Variant → bool`
- `Vector3 != Variant → bool`
- `Vector3 unary-  → Vector3`
- `Vector3 unary+  → Vector3`
- `Vector3 not  → bool`
- `Vector3 * int → Vector3`
- `Vector3 / int → Vector3`
- `Vector3 * float → Vector3`
- `Vector3 / float → Vector3`
- `Vector3 == Vector3 → bool`
- `Vector3 != Vector3 → bool`
- `Vector3 < Vector3 → bool`
- `Vector3 <= Vector3 → bool`
- `Vector3 > Vector3 → bool`
- `Vector3 >= Vector3 → bool`
- `Vector3 + Vector3 → Vector3`
- `Vector3 - Vector3 → Vector3`
- `Vector3 * Vector3 → Vector3`
- `Vector3 / Vector3 → Vector3`
- `Vector3 * Quaternion → Vector3`
- `Vector3 * Basis → Vector3`
- `Vector3 * Transform3D → Vector3`
- `Vector3 in Dictionary → bool`
- `Vector3 in Array → bool`
- `Vector3 in PackedVector3Array → bool`
- Конструктор ABI №0 · `Vector3()`
- Конструктор ABI №1 · `Vector3(from: Vector3)`
- Конструктор ABI №2 · `Vector3(from: Vector3i)`
- Конструктор ABI №3 · `Vector3(x: float, y: float, z: float)`
