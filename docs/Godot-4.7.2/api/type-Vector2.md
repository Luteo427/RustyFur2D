# Vector2

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Vector2.xml)

Двумерный 2D вектор, использующий координаты с плавающей точкой.

Структура из 2 элементов, которая может использоваться для представления 2D-координат или любой другой пары числовых значений.
Она использует координаты с плавающей точкой. По умолчанию эти значения с плавающей точкой используют 32-битную точность, в отличие от [float](type-float.md), который всегда 64-битный. Если требуется двойная точность, скомпилируйте движок с опцией `precision=double`.
См. [Vector2i](type-Vector2i.md) для его целочисленного аналога.
**Примечание:** В логическом контексте Vector2 будет оцениваться как `false`, если он равен `Vector2(0, 0)`. В противном случае Vector2 всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)
- [Advanced vector math](../manual/tutorials/math/vectors_advanced.html)
- [3Blue1Brown Essence of Linear Algebra](https://www.youtube.com/playlist?list=PLZHQObOWTQDPD3MizzM2xVFitgF8hE_ab)
- [Matrix Transform Demo](https://godotengine.org/asset-library/asset/2787)
- [All 2D Demos](https://github.com/godotengine/godot-demo-projects/tree/master/2d)

## Методы

<a id="entry-630e75b55d33fb"></a>

### `abs() → Vector2`

[vector2.h, строка 174](../source/core/9122c6ae75e45f.html#f22)

Модификаторы `const`

Возвращает новый вектор в котором все компоненты будут абсолютными значениями (т.е положительными).

<a id="entry-762d8fdaadbbbf"></a>

### `angle() → float`

[vector2.cpp, строка 36](../source/core/43c9bf8c58fa9b.html#f0)

Модификаторы `const`

Возвращает угол этого вектора относительно положительной оси X, или вектора `(1, 0)`, в радианах.
Например, `Vector2.RIGHT.angle()` вернет ноль, `Vector2.DOWN.angle()` вернет `PI / 2` (четверть оборота, или 90 градусов), а `Vector2(1, -1).angle()` вернет `-PI / 4` (минус восьмая оборота, или -45 градусов).
Это эквивалентно вызову `@GlobalScope.atan2` с `y` и `x`.
[Иллюстрация возвращаемого угла.](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/vector2_angle.png)

<a id="entry-0d26f271b36aed"></a>

### `angle_to(to: Vector2) → float`

[vector2.cpp, строка 90](../source/core/43c9bf8c58fa9b.html#f9)

Модификаторы `const`

Возвращает знаковый угол к заданному вектору в радианах. Результат находится в диапазоне от `-PI` до `PI` (включительно).
[Иллюстрация возвращаемого угла.](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/vector2_angle_to.png)

<a id="entry-a800524777c439"></a>

### `angle_to_point(to: Vector2) → float`

[vector2.cpp, строка 94](../source/core/43c9bf8c58fa9b.html#f10)

Модификаторы `const`

Возвращает знаковый угол между осью X и линией, проведенной от этого вектора к точке `to`, в радианах. Результат варьируется от `-PI` до `PI` (включительно).
`a.angle_to_point(b)` эквивалентно `(b - a).angle()`. См. также `angle`.
[Иллюстрация возвращаемого угла.](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/vector2_angle_to_point.png)

<a id="entry-7eb6e5f8633c4c"></a>

### `aspect() → float`

[vector2.h, строка 191](../source/core/9122c6ae75e45f.html#f24)

Модификаторы `const`

Возвращает соотношение сторон этого вектора, равное `x` делению на `y`.

<a id="entry-c305f369c18790"></a>

### `bezier_derivative(control_1: Vector2, control_2: Vector2, end: Vector2, t: float) → Vector2`

[vector2.h, строка 316](../source/core/9122c6ae75e45f.html#f60)

Модификаторы `const`

Возвращает производную по заданному `t` на [кривой Безье](https://en.wikipedia.org/wiki/B%C3%A9zier_curve), определенной этим вектором и заданными точками `control_1`, `control_2` и `end`.

<a id="entry-36d34f08183c1a"></a>

### `bezier_interpolate(control_1: Vector2, control_2: Vector2, end: Vector2, t: float) → Vector2`

[vector2.h, строка 309](../source/core/9122c6ae75e45f.html#f59)

Модификаторы `const`

Возвращает точку с заданным `t` на [кривой Безье](https://en.wikipedia.org/wiki/B%C3%A9zier_curve), определенной этим вектором и заданными точками `control_1`, `control_2` и `end`.

<a id="entry-f9c194f9e02b14"></a>

### `bounce(n: Vector2) → Vector2`

[vector2.cpp, строка 192](../source/core/43c9bf8c58fa9b.html#f28)

Модификаторы `const`

Возвращает вектор, «отскочивший» от линии, определенной заданной нормалью `n`, перпендикулярной линии.
**Примечание:** `bounce` выполняет операцию, которую большинство движков и фреймворков называют `reflect()`.

<a id="entry-78742232115297"></a>

### `ceil() → Vector2`

[vector2.cpp, строка 114](../source/core/43c9bf8c58fa9b.html#f15)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены в большую сторону (в сторону положительной бесконечности).

<a id="entry-b24fd0aa680527"></a>

### `clamp(min: Vector2, max: Vector2) → Vector2`

[vector2.cpp, строка 142](../source/core/43c9bf8c58fa9b.html#f21)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-1aee60a72f1848"></a>

### `clampf(min: float, max: float) → Vector2`

[vector2.cpp, строка 148](../source/core/43c9bf8c58fa9b.html#f22)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-187805f837f434"></a>

### `cross(with: Vector2) → float`

[vector2.cpp, строка 102](../source/core/43c9bf8c58fa9b.html#f12)

Модификаторы `const`

Возвращает 2D-аналог векторного произведения для этого вектора и `with`.
Это знаковая площадь параллелограмма, образованного двумя векторами. Если второй вектор отстоит по часовой стрелке от первого вектора, то векторное произведение будет положительной площадью. Если против часовой стрелки, то векторное произведение будет отрицательной площадью. Если два вектора параллельны, это возвращает ноль, что делает его полезным для проверки параллельности двух векторов.
**Примечание:** Взаимное произведение не определено в 2D математически. Этот метод встраивает 2D-векторы в плоскость XY 3D-пространства и использует компонент Z их векторного произведения в качестве аналога.

<a id="entry-aabf737731c05f"></a>

### `cubic_interpolate(b: Vector2, pre_a: Vector2, post_b: Vector2, weight: float) → Vector2`

[vector2.h, строка 295](../source/core/9122c6ae75e45f.html#f57)

Модификаторы `const`

Выполняет кубическую интерполяцию между этим вектором и `b`, используя `pre_a` и `post_b` в качестве дескрипторов, и возвращает результат в позиции `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции.

<a id="entry-db4e7b6ccdb3f3"></a>

### `cubic_interpolate_in_time(b: Vector2, pre_a: Vector2, post_b: Vector2, weight: float, b_t: float, pre_a_t: float, post_b_t: float) → Vector2`

[vector2.h, строка 302](../source/core/9122c6ae75e45f.html#f58)

Модификаторы `const`

Выполняет кубическую интерполяцию между этим вектором и `b`, используя `pre_a` и `post_b` в качестве дескрипторов, и возвращает результат в позиции `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции. 
Он может выполнять более плавную интерполяцию, чем `cubic_interpolate` по значениям времени.

<a id="entry-cc15e26341ff17"></a>

### `direction_to(to: Vector2) → Vector2`

[vector2.h, строка 323](../source/core/9122c6ae75e45f.html#f61)

Модификаторы `const`

Возвращает нормализованный вектор, указывающий из этого вектора на `to`.
`a.direction_to(b)` эквивалентно `(b - a).normalized()`. См. также `normalized`.

<a id="entry-f91e9044ff52e2"></a>

### `distance_squared_to(to: Vector2) → float`

[vector2.cpp, строка 86](../source/core/43c9bf8c58fa9b.html#f8)

Модификаторы `const`

Возвращает квадрат [евклидова расстояния](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.
Этот метод работает быстрее, чем `distance_to`, поэтому предпочитайте его, если вам нужно сравнить векторы или вам нужен квадрат расстояния для какой-либо формулы.

<a id="entry-794c30e3077618"></a>

### `distance_to(to: Vector2) → float`

[vector2.cpp, строка 82](../source/core/43c9bf8c58fa9b.html#f7)

Модификаторы `const`

Возвращает [евклидово расстояние](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.

<a id="entry-5e2b03d2741e53"></a>

### `dot(with: Vector2) → float`

[vector2.cpp, строка 98](../source/core/43c9bf8c58fa9b.html#f11)

Модификаторы `const`

Возвращает скалярное произведение этого вектора и `with`. Это можно использовать для сравнения угла между двумя векторами. Например, это можно использовать для определения того, смотрит ли враг на игрока.
Скалярное произведение будет равно `0` для прямого угла (90 градусов), больше 0 для углов уже 90 градусов и меньше 0 для углов шире 90 градусов.
При использовании единичных (нормализованных) векторов результат всегда будет между `-1.0` (угол 180 градусов), когда векторы смотрят в противоположных направлениях, и `1.0` (угол 0 градусов), когда векторы выровнены.
**Примечание:** `a.dot(b)` эквивалентно `b.dot(a)`.

<a id="entry-32814366ff1b8d"></a>

### `floor() → Vector2`

[vector2.cpp, строка 110](../source/core/43c9bf8c58fa9b.html#f14)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены в меньшую сторону (в сторону отрицательной бесконечности).

<a id="entry-3c5910952a2bf6"></a>

### `from_angle(angle: float) → Vector2`

[vector2.cpp, строка 40](../source/core/43c9bf8c58fa9b.html#f1)

Модификаторы `static`

Создает [Vector2](type-Vector2.md), повернутый на заданный `angle` в радианах. Это эквивалентно выполнению `Vector2(cos(angle), sin(angle))` или `Vector2.RIGHT.rotated(angle)`.


```
print(Vector2.from_angle(0)) # Выводит (1.0, 0.0)
print(Vector2(1, 0).angle()) # Выводит 0.0, что является углом, использованным выше.
print(Vector2.from_angle(PI / 2)) # Выводит (0.0, 1.0)
```


**Примечание:** Длина возвращаемого [Vector2](type-Vector2.md) составляет *приблизительно* `1.0`, но не гарантируется, что она будет равна точно `1.0` из-за проблем с точностью чисел с плавающей точкой. Вызовите `normalized` для возвращенного [Vector2](type-Vector2.md), если вам требуется единичный вектор.

<a id="entry-906cd7dfda732a"></a>

### `is_equal_approx(to: Vector2) → bool`

[vector2.cpp, строка 203](../source/core/43c9bf8c58fa9b.html#f30)

Модификаторы `const`

Возвращает `true`, если этот вектор и `to` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[vector2.cpp, строка 215](../source/core/43c9bf8c58fa9b.html#f33)

Модификаторы `const`

Возвращает `true`, если этот вектор конечен, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-cd7bce61a93cf2"></a>

### `is_normalized() → bool`

[vector2.cpp, строка 77](../source/core/43c9bf8c58fa9b.html#f6)

Модификаторы `const`

Возвращает `true`, если вектор нормализован, т.е. его длина приблизительно равна 1.

<a id="entry-f81646a9063052"></a>

### `is_zero_approx() → bool`

[vector2.cpp, строка 211](../source/core/43c9bf8c58fa9b.html#f32)

Модификаторы `const`

Возвращает `true`, если значения этого вектора приблизительно равны нулю, выполняя `@GlobalScope.is_zero_approx` для каждого компонента. 
Этот метод быстрее, чем использование `is_equal_approx` с одним значением в качестве нулевого вектора.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[vector2.cpp, строка 44](../source/core/43c9bf8c58fa9b.html#f2)

Модификаторы `const` · keywords `size`

Возвращает длину (величину) данного вектора.

<a id="entry-e3e948d1f7bb9a"></a>

### `length_squared() → float`

[vector2.cpp, строка 48](../source/core/43c9bf8c58fa9b.html#f3)

Модификаторы `const`

Возвращает длину данного вектора в квадрате.
Этот метод выполняется быстрее, чем `length`, поэтому он предпочтительнее если вам нужно сравнить векторы или нужно расстояние в квадрате для какой-либо формулы.

<a id="entry-ba49e4ab0ab6c4"></a>

### `lerp(to: Vector2, weight: float) → Vector2`

[vector2.h, строка 275](../source/core/9122c6ae75e45f.html#f55)

Модификаторы `const` · keywords `interpolate`

Возвращает результат линейной интерполяции между данным вектором и `to` на величину `weight`. `weight` находится в диапазоне от `0.0` до `1.0`, что представляет собой величину интерполяции.

<a id="entry-00154f1a6b6141"></a>

### `limit_length(length: float = 1.0) → Vector2`

[vector2.cpp, строка 166](../source/core/43c9bf8c58fa9b.html#f25)

Модификаторы `const` · keywords `clamp, saturate, truncate`

Возвращает вектор с максимальной длиной, ограничивая его длину до `length`. Если вектор не конечен, результат не определен.

<a id="entry-7b07a1d7be55ec"></a>

### `max(with: Vector2) → Vector2`

[vector2.h, строка 104](../source/core/9122c6ae75e45f.html#f8)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector2(maxf(x, with.x), maxf(y, with.y))`.

<a id="entry-e5ce25c447a7c1"></a>

### `max_axis_index() → int`

[vector2.h, строка 82](../source/core/9122c6ae75e45f.html#f4)

Модификаторы `const`

Возвращает ось наибольшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_X`.

<a id="entry-e32a6f70d1ecce"></a>

### `maxf(with: float) → Vector2`

[vector2.h, строка 108](../source/core/9122c6ae75e45f.html#f9)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector2(maxf(x, with), maxf(y, with))`.

<a id="entry-a5a5055e38cca0"></a>

### `min(with: Vector2) → Vector2`

[vector2.h, строка 96](../source/core/9122c6ae75e45f.html#f6)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector2(minf(x, with.x), minf(y, with.y))`.

<a id="entry-9f9fe094468f7b"></a>

### `min_axis_index() → int`

[vector2.h, строка 78](../source/core/9122c6ae75e45f.html#f3)

Модификаторы `const`

Возвращает ось наименьшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_Y`.

<a id="entry-ec209b673c0ccf"></a>

### `minf(with: float) → Vector2`

[vector2.h, строка 100](../source/core/9122c6ae75e45f.html#f7)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector2(minf(x, with), minf(y, with))`.

<a id="entry-0f036309ba555b"></a>

### `move_toward(to: Vector2, delta: float) → Vector2`

[vector2.cpp, строка 177](../source/core/43c9bf8c58fa9b.html#f26)

Модификаторы `const`

Возвращает новый вектор, смещенный к `to` на фиксированную величину `delta`. Не выйдет за пределы конечного значения.

<a id="entry-7eb0f8c538ee47"></a>

### `normalized() → Vector2`

[vector2.cpp, строка 71](../source/core/43c9bf8c58fa9b.html#f5)

Модификаторы `const`

Возвращает результат масштабирования вектора до единичной длины. Эквивалентно `v / v.length()`. Возвращает `(0, 0)`, если `v.length() == 0`. См. также `is_normalized`.
**Примечание:** Эта функция может возвращать неверные значения, если длина входного вектора близка к нулю.

<a id="entry-2c9fa9c3164170"></a>

### `orthogonal() → Vector2`

[vector2.h, строка 179](../source/core/9122c6ae75e45f.html#f23)

Модификаторы `const`

Возвращает перпендикулярный вектор, повернутый на 90 градусов против часовой стрелки по сравнению с исходным, с той же длиной.

<a id="entry-f8b8d1b10b7744"></a>

### `posmod(mod: float) → Vector2`

[vector2.cpp, строка 130](../source/core/43c9bf8c58fa9b.html#f18)

Модификаторы `const`

Возвращает вектор, состоящий из `@GlobalScope.fposmod` компонентов этого вектора и `mod`.

<a id="entry-ffea77025846c4"></a>

### `posmodv(modv: Vector2) → Vector2`

[vector2.cpp, строка 134](../source/core/43c9bf8c58fa9b.html#f19)

Модификаторы `const`

Возвращает вектор, состоящий из `@GlobalScope.fposmod` компонентов этого вектора и компонентов `modv`.

<a id="entry-20a916c86db353"></a>

### `project(b: Vector2) → Vector2`

[vector2.cpp, строка 138](../source/core/43c9bf8c58fa9b.html#f20)

Модификаторы `const`

Возвращает новый вектор, полученный в результате проецирования этого вектора на заданный вектор `b`. Результирующий новый вектор параллелен `b`. См. также `slide`.
**Примечание:** Если вектор `b` является нулевым вектором, компоненты результирующего нового вектора будут `@GDScript.NAN`.

<a id="entry-3306127293bc38"></a>

### `reflect(line: Vector2) → Vector2`

[vector2.cpp, строка 196](../source/core/43c9bf8c58fa9b.html#f29)

Модификаторы `const`

Возвращает результат отражения вектора от линии, заданной заданным вектором направления `line`.
**Примечание:** `reflect` отличается от того, что другие движки и фреймворки называют `reflect()`. В других движках `reflect()` принимает нормальное направление, которое является направлением, перпендикулярным линии. В Godot вы указываете направление линии напрямую. См. также `bounce`, который делает то, что большинство движков называют `reflect()`.

<a id="entry-4e641abc7b2632"></a>

### `rotated(angle: float) → Vector2`

[vector2.cpp, строка 122](../source/core/43c9bf8c58fa9b.html#f17)

Модификаторы `const`

Возвращает результат поворота этого вектора на `angle` (в радианах). См. также `@GlobalScope.deg_to_rad`.

<a id="entry-6cdf9a7910a265"></a>

### `round() → Vector2`

[vector2.cpp, строка 118](../source/core/43c9bf8c58fa9b.html#f16)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены до ближайшего целого числа, а половинные значения округлены от нуля.

<a id="entry-93c2a5dba9ce8e"></a>

### `sign() → Vector2`

[vector2.cpp, строка 106](../source/core/43c9bf8c58fa9b.html#f13)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент установлен на `1.0`, если он положительный, `-1.0`, если он отрицательный, и `0.0`, если он равен нулю. Результат идентичен вызову `@GlobalScope.sign` для каждого компонента.

<a id="entry-4a032c598090ad"></a>

### `slerp(to: Vector2, weight: float) → Vector2`

[vector2.h, строка 282](../source/core/9122c6ae75e45f.html#f56)

Модификаторы `const` · keywords `interpolate`

Возвращает результат сферической линейной интерполяции между этим вектором и `to` на величину `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции.
Этот метод также обрабатывает интерполяцию длин, если входные векторы имеют разную длину. Для особого случая, когда один или оба входных вектора имеют нулевую длину, этот метод ведет себя как `lerp`.

<a id="entry-49685eeecd4660"></a>

### `slide(n: Vector2) → Vector2`

[vector2.cpp, строка 185](../source/core/43c9bf8c58fa9b.html#f27)

Модификаторы `const`

Возвращает новый вектор, полученный в результате скольжения этого вектора вдоль линии с нормалью `n`. Результирующий новый вектор перпендикулярен `n` и эквивалентен этому вектору за вычетом его проекции на `n`. См. также `project`.
**Примечание:** Вектор `n` должен быть нормализован. См. также `normalized`.

<a id="entry-f3c39702b4c582"></a>

### `snapped(step: Vector2) → Vector2`

[vector2.cpp, строка 154](../source/core/43c9bf8c58fa9b.html#f23)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному соответствующего компонента в `step`. Это также можно использовать для округления компонентов до произвольного числа десятичных знаков.

<a id="entry-a0d48ec8da1df4"></a>

### `snappedf(step: float) → Vector2`

[vector2.cpp, строка 160](../source/core/43c9bf8c58fa9b.html#f24)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному `step`. Это также можно использовать для округления компонентов до произвольного числа десятичных знаков.

## Конструкторы

<a id="entry-ba9cb128ca7e9a"></a>

### `Vector2() → Vector2`

[vector2.h, строка 203](../source/core/9122c6ae75e45f.html#f26) · [vector2.h, строка 205](../source/core/9122c6ae75e45f.html#f27) · [Vector2.cs, строка 767](../source/modules/68c47e3c05946e.html#f48)

Создает инициализированный по умолчанию [Vector2](type-Vector2.md), где все компоненты установлены в `0`.

<a id="entry-b63ecd43a6dda8"></a>

### `Vector2(from: Vector2) → Vector2`

[vector2.h, строка 203](../source/core/9122c6ae75e45f.html#f26) · [vector2.h, строка 205](../source/core/9122c6ae75e45f.html#f27) · [Vector2.cs, строка 767](../source/modules/68c47e3c05946e.html#f48)

Создает [Vector2](type-Vector2.md) как копию заданного [Vector2](type-Vector2.md).

<a id="entry-522caa0c931a2d"></a>

### `Vector2(from: Vector2i) → Vector2`

[vector2.h, строка 203](../source/core/9122c6ae75e45f.html#f26) · [vector2.h, строка 205](../source/core/9122c6ae75e45f.html#f27) · [Vector2.cs, строка 767](../source/modules/68c47e3c05946e.html#f48)

Создает новый [Vector2](type-Vector2.md) из [Vector2i](type-Vector2i.md).

<a id="entry-aaf0564dd423fb"></a>

### `Vector2(x: float, y: float) → Vector2`

[vector2.h, строка 203](../source/core/9122c6ae75e45f.html#f26) · [vector2.h, строка 205](../source/core/9122c6ae75e45f.html#f27) · [Vector2.cs, строка 767](../source/modules/68c47e3c05946e.html#f48)

Создает новый [Vector2](type-Vector2.md) из заданных `x` и `y`.

## Операторы

<a id="entry-b4486215306aa0"></a>

### `operator !=(right: Vector2) → bool`

Возвращает `true`, если векторы не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-e7c8c7945b2b41"></a>

### `operator *(right: Transform2D) → Vector2`

Обратно преобразует (умножает) [Vector2](type-Vector2.md) на заданную матрицу преобразования [Transform2D](type-Transform2D.md), при условии, что базис преобразования ортонормален (т. е. поворот/отражение хороши, масштабирование/перекос — нет).
`vector * transform` эквивалентно `transform.inverse() * vector`. См. `Transform2D.inverse`.
Для преобразования с помощью обратного аффинного преобразования (например, с масштабированием) вместо него можно использовать `transform.affine_inverse() * vector`. См. `Transform2D.affine_inverse`.

<a id="entry-95cbe0fc234a81"></a>

### `operator *(right: Vector2) → Vector2`

Умножает каждый компонент [Vector2](type-Vector2.md) на компоненты заданного [Vector2](type-Vector2.md).


```
print(Vector2(10, 20) * Vector2(3, 4)) # Выводит (30.0, 80.0)
```

<a id="entry-d171ffed133032"></a>

### `operator *(right: float) → Vector2`

Умножает каждый компонент [Vector2](type-Vector2.md) на заданное [float](type-float.md).

<a id="entry-b7d3d2b38da8e8"></a>

### `operator *(right: int) → Vector2`

Умножает каждый компонент [Vector2](type-Vector2.md) на заданное [int](type-int.md).

<a id="entry-8a13384dbc50f8"></a>

### `operator +(right: Vector2) → Vector2`

Добавляет каждый компонент [Vector2](type-Vector2.md) к компонентам указанного [Vector2](type-Vector2.md).


```
print(Vector2(10, 20) + Vector2(3, 4)) # Prints (13.0, 24.0)
```

<a id="entry-f17d4d93842a83"></a>

### `operator -(right: Vector2) → Vector2`

Вычитает каждый компонент [Vector2](type-Vector2.md) из компонентов заданного [Vector2](type-Vector2.md).


```
print(Vector2(10, 20) - Vector2(3, 4)) # Print (7.0, 16.0)
```

<a id="entry-876c554f42aeff"></a>

### `operator /(right: Vector2) → Vector2`

Делит каждый компонент [Vector2](type-Vector2.md) на компоненты заданного [Vector2](type-Vector2.md).


```
print(Vector2(10, 20) / Vector2(2, 5)) # Prints (5.0, 4.0)
```

<a id="entry-72bf4696174a7d"></a>

### `operator /(right: float) → Vector2`

Делит каждый компонент [Vector2](type-Vector2.md) на заданное [float](type-float.md).

<a id="entry-14c8ec6c3bb9e7"></a>

### `operator /(right: int) → Vector2`

Делит каждый компонент [Vector2](type-Vector2.md) на заданное [int](type-int.md).

<a id="entry-627568cd609892"></a>

### `operator <(right: Vector2) → bool`

Сравнивает два вектора [Vector2](type-Vector2.md), сначала проверяя, меньше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-c6c0211b0dcd1b"></a>

### `operator <=(right: Vector2) → bool`

Сравнивает два вектора [Vector2](type-Vector2.md), сначала проверяя, меньше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-7fb798bb4280b9"></a>

### `operator ==(right: Vector2) → bool`

Возвращает `true`, если векторы точно равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-0c1e76064e7725"></a>

### `operator >(right: Vector2) → bool`

Сравнивает два вектора [Vector2](type-Vector2.md), сначала проверяя, больше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-64eccb1030a8ff"></a>

### `operator >=(right: Vector2) → bool`

Сравнивает два вектора [Vector2](type-Vector2.md), сначала проверяя, больше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-803c4327690227"></a>

### `operator [](index: int) → float`

Доступ к компонентам вектора осуществляется с помощью их `index`. `v[0]` эквивалентно `v.x`, а `v[1]` эквивалентно `v.y`.

<a id="entry-f8c2825bbaa2f4"></a>

### `operator unary+() → Vector2`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-3cda1059382684"></a>

### `operator unary-() → Vector2`

Возвращает отрицательное значение [Vector2](type-Vector2.md). Это то же самое, что и запись `Vector2(-v.x, -v.y)`. Эта операция меняет направление вектора, сохраняя ту же величину. С плавающей точкой число ноль может быть как положительным, так и отрицательным.

## Свойства

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `float` · По умолчанию `0.0`

X компонент вектора. Может быть доступен через индекс `[0]`.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `float` · По умолчанию `0.0`

Y компонент вектора. Может быть доступен через индекс `[1]`.

## Константы и перечисления

<a id="entry-6d3982b53367e1"></a>

### `AXIS_X`

Значение `0` · Перечисление `Axis`

Перечисленное значение для оси X. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-d6b235f48e05bc"></a>

### `AXIS_Y`

Значение `1` · Перечисление `Axis`

Перечисленное значение для оси Y. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-8f4882e88ea3e5"></a>

### `ZERO`

Значение `Vector2(0, 0)`

Нулевой вектор — вектор у которого все координаты равны `0`.

<a id="entry-4ef0f4d3e70e00"></a>

### `ONE`

Значение `Vector2(1, 1)`

Вектор-единица — вектор у которого все координаты равны `1`.

<a id="entry-1a104678ae0ffb"></a>

### `INF`

Значение `Vector2(inf, inf)`

Вектор бесконечности, вектор, все компоненты которого установлены в `@GDScript.INF`.

<a id="entry-16c5413b077c36"></a>

### `LEFT`

Значение `Vector2(-1, 0)`

Левый единичный вектор. Представляет направление влево.

<a id="entry-850826d52c74bd"></a>

### `RIGHT`

Значение `Vector2(1, 0)`

Правый единичный вектор. Представляет направление вправо.

<a id="entry-b2212013823f56"></a>

### `UP`

Значение `Vector2(0, -1)`

Up единичный вектор вверх. Y направлен вниз в 2D, поэтому этот вектор указывает на -Y.

<a id="entry-4046a06efc83c8"></a>

### `DOWN`

Значение `Vector2(0, 1)`

Down - единичный вектор вниз. Y направлен вниз в 2D, поэтому этот вектор указывает на +Y.

## Реализация в исходниках

- [core/math/vector2.cpp](../source/core/43c9bf8c58fa9b.html)
- [core/math/vector2.h](../source/core/9122c6ae75e45f.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `float`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Vector2 == Variant → bool`
- `Vector2 != Variant → bool`
- `Vector2 unary-  → Vector2`
- `Vector2 unary+  → Vector2`
- `Vector2 not  → bool`
- `Vector2 * int → Vector2`
- `Vector2 / int → Vector2`
- `Vector2 * float → Vector2`
- `Vector2 / float → Vector2`
- `Vector2 == Vector2 → bool`
- `Vector2 != Vector2 → bool`
- `Vector2 < Vector2 → bool`
- `Vector2 <= Vector2 → bool`
- `Vector2 > Vector2 → bool`
- `Vector2 >= Vector2 → bool`
- `Vector2 + Vector2 → Vector2`
- `Vector2 - Vector2 → Vector2`
- `Vector2 * Vector2 → Vector2`
- `Vector2 / Vector2 → Vector2`
- `Vector2 * Transform2D → Vector2`
- `Vector2 in Dictionary → bool`
- `Vector2 in Array → bool`
- `Vector2 in PackedVector2Array → bool`
- Конструктор ABI №0 · `Vector2()`
- Конструктор ABI №1 · `Vector2(from: Vector2)`
- Конструктор ABI №2 · `Vector2(from: Vector2i)`
- Конструктор ABI №3 · `Vector2(x: float, y: float)`
