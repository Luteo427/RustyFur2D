# Vector2i

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Vector2i.xml)

Двумерный вектор, использующий целочисленные координаты.

Структура из 2 элементов, которая может использоваться для представления координат 2D-сетки или любой другой пары целых чисел.
Она использует целочисленные координаты и поэтому предпочтительнее [Vector2](type-Vector2.md), когда требуется наивысшая точность. Обратите внимание, что значения ограничены 32 битами, и в отличие от [Vector2](type-Vector2.md) это нельзя настроить с помощью параметра сборки движка. Используйте [int](type-int.md) или [PackedInt64Array](type-PackedInt64Array.md), если требуются 64-битные значения.
**Примечание:** В булевом контексте Vector2i будет оцениваться как `false`, если он равен `Vector2i(0, 0)`. В противном случае Vector2i всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)
- [3Blue1Brown Essence of Linear Algebra](https://www.youtube.com/playlist?list=PLZHQObOWTQDPD3MizzM2xVFitgF8hE_ab)

## Методы

<a id="entry-c36cc7e37a224b"></a>

### `abs() → Vector2i`

[vector2i.h, строка 142](../source/core/1a029c7a78d7fc.html#f21)

Модификаторы `const`

Возвращает новый вектор в котором все компоненты будут абсолютными значениями (т.е положительными).

<a id="entry-7eb6e5f8633c4c"></a>

### `aspect() → float`

[vector2i.h, строка 140](../source/core/1a029c7a78d7fc.html#f19)

Модификаторы `const`

Возвращает соотношение сторон данного вектора, отношение `x` к `y`.

<a id="entry-7e8b6d3dbeaf2b"></a>

### `clamp(min: Vector2i, max: Vector2i) → Vector2i`

[vector2i.cpp, строка 36](../source/core/dbb3508ec722f4.html#f0)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-2a290b9a625bc4"></a>

### `clampi(min: int, max: int) → Vector2i`

[vector2i.cpp, строка 42](../source/core/dbb3508ec722f4.html#f1)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-53c6d28234430a"></a>

### `distance_squared_to(to: Vector2i) → int`

[vector2i.h, строка 106](../source/core/1a029c7a78d7fc.html#f10)

Модификаторы `const`

Возвращает квадрат [евклидова расстояния](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.
Этот метод работает быстрее, чем `distance_to`, поэтому предпочитайте его, если вам нужно сравнить векторы или вам нужен квадрат расстояния для какой-либо формулы.

<a id="entry-09ad303f8c1caf"></a>

### `distance_to(to: Vector2i) → float`

[vector2i.h, строка 102](../source/core/1a029c7a78d7fc.html#f9)

Модификаторы `const`

Возвращает [евклидово расстояние](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[vector2i.cpp, строка 64](../source/core/dbb3508ec722f4.html#f5)

Модификаторы `const` · keywords `size`

Возвращает длину (величину) данного вектора.

<a id="entry-d16d77f72f7270"></a>

### `length_squared() → int`

[vector2i.cpp, строка 60](../source/core/dbb3508ec722f4.html#f4)

Модификаторы `const`

Возвращает длину данного вектора в квадрате.
Этот метод выполняется быстрее, чем `length`, поэтому он предпочтительнее если вам нужно сравнить векторы или нужно расстояние в квадрате для какой-либо формулы.

<a id="entry-a998ec29a36752"></a>

### `max(with: Vector2i) → Vector2i`

[vector2i.h, строка 94](../source/core/1a029c7a78d7fc.html#f7)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector2i(maxi(x, with.x), maxi(y, with.y))`.

<a id="entry-e5ce25c447a7c1"></a>

### `max_axis_index() → int`

[vector2i.h, строка 82](../source/core/1a029c7a78d7fc.html#f4)

Модификаторы `const`

Возвращает ось наибольшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_X`.

<a id="entry-6042f0defc6c20"></a>

### `maxi(with: int) → Vector2i`

[vector2i.h, строка 98](../source/core/1a029c7a78d7fc.html#f8)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector2i(maxi(x, with), maxi(y, with))`.

<a id="entry-e2f83661ed01c5"></a>

### `min(with: Vector2i) → Vector2i`

[vector2i.h, строка 86](../source/core/1a029c7a78d7fc.html#f5)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентный `Vector2i(mini(x, with.x), mini(y, with.y))`.

<a id="entry-9f9fe094468f7b"></a>

### `min_axis_index() → int`

[vector2i.h, строка 78](../source/core/1a029c7a78d7fc.html#f3)

Модификаторы `const`

Возвращает ось наименьшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_Y`.

<a id="entry-e8fbf42e5dd56c"></a>

### `mini(with: int) → Vector2i`

[vector2i.h, строка 90](../source/core/1a029c7a78d7fc.html#f6)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector2i(mini(x, with), mini(y, with))`.

<a id="entry-ccd6c13926d324"></a>

### `sign() → Vector2i`

[vector2i.h, строка 141](../source/core/1a029c7a78d7fc.html#f20)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент установлен на `1`, если он положительный, `-1`, если он отрицательный, и `0`, если он равен нулю. Результат идентичен вызову `@GlobalScope.sign` для каждого компонента.

<a id="entry-2c8b042e0bed7d"></a>

### `snapped(step: Vector2i) → Vector2i`

[vector2i.cpp, строка 48](../source/core/dbb3508ec722f4.html#f2)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному соответствующего компонента в `step`.

<a id="entry-a358f0e3b7e116"></a>

### `snappedi(step: int) → Vector2i`

[vector2i.cpp, строка 54](../source/core/dbb3508ec722f4.html#f3)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному `step`.

## Конструкторы

<a id="entry-6e598c6a165a8b"></a>

### `Vector2i() → Vector2i`

[vector2i.h, строка 158](../source/core/1a029c7a78d7fc.html#f23) · [vector2i.h, строка 160](../source/core/1a029c7a78d7fc.html#f24)

Создает инициализированный по умолчанию [Vector2i](type-Vector2i.md) со всеми компонентами, установленными в `0`.

<a id="entry-99bab5c1452e26"></a>

### `Vector2i(from: Vector2i) → Vector2i`

[vector2i.h, строка 158](../source/core/1a029c7a78d7fc.html#f23) · [vector2i.h, строка 160](../source/core/1a029c7a78d7fc.html#f24)

Создает [Vector2i](type-Vector2i.md) как копию заданного [Vector2i](type-Vector2i.md).

<a id="entry-318100a56f86e4"></a>

### `Vector2i(from: Vector2) → Vector2i`

[vector2i.h, строка 158](../source/core/1a029c7a78d7fc.html#f23) · [vector2i.h, строка 160](../source/core/1a029c7a78d7fc.html#f24)

Создает новый [Vector2i](type-Vector2i.md) из заданного [Vector2](type-Vector2.md) путем усечения дробных частей компонентов (округление в сторону нуля). Для другого поведения рассмотрите возможность передачи результата `Vector2.ceil`, `Vector2.floor` или `Vector2.round` этому конструктору.

<a id="entry-fcd6c3ef336133"></a>

### `Vector2i(x: int, y: int) → Vector2i`

[vector2i.h, строка 158](../source/core/1a029c7a78d7fc.html#f23) · [vector2i.h, строка 160](../source/core/1a029c7a78d7fc.html#f24)

Создает новый [Vector2i](type-Vector2i.md) из заданных `x` и `y`.

## Операторы

<a id="entry-5581000b38d28e"></a>

### `operator !=(right: Vector2i) → bool`

Возвращает `true`, если векторы не равны.

<a id="entry-2c990ed2a4a6b1"></a>

### `operator %(right: Vector2i) → Vector2i`

Получает остаток каждого компонента [Vector2i](type-Vector2i.md) с компонентами заданного [Vector2i](type-Vector2i.md). Эта операция использует усеченное деление, которое часто нежелательно, поскольку оно плохо работает с отрицательными числами. Рассмотрите возможность использования `@GlobalScope.posmod` вместо этого, если вы хотите обрабатывать отрицательные числа.


```
print(Vector2i(10, -20) % Vector2i(7, 8)) # Prints (3, -4)
```

<a id="entry-ba34bc9468a549"></a>

### `operator %(right: int) → Vector2i`

Получает остаток каждого компонента [Vector2i](type-Vector2i.md) с заданным [int](type-int.md). Эта операция использует усеченное деление, которое часто нежелательно, поскольку оно плохо работает с отрицательными числами. Рассмотрите возможность использования `@GlobalScope.posmod` вместо этого, если вы хотите обрабатывать отрицательные числа.


```
print(Vector2i(10, -20) % 7) # Prints (3, -6)
```

<a id="entry-ca81df85cbd194"></a>

### `operator *(right: Vector2i) → Vector2i`

Умножает каждый компонент [Vector2i](type-Vector2i.md) на компоненты заданного [Vector2i](type-Vector2i.md).


```
print(Vector2i(10, 20) * Vector2i(3, 4)) # Выводит (30, 80)
```

<a id="entry-d171ffed133032"></a>

### `operator *(right: float) → Vector2`

Умножает каждый компонент [Vector2i](type-Vector2i.md) на заданный [float](type-float.md). Возвращает [Vector2](type-Vector2.md).


```
print(Vector2i(10, 15) * 0.9) # Выводит (9.0, 13.5)
```

<a id="entry-94a81c2b8badb3"></a>

### `operator *(right: int) → Vector2i`

Умножает каждый компонент [Vector2i](type-Vector2i.md) на заданное [int](type-int.md).

<a id="entry-c920eb7e5760f8"></a>

### `operator +(right: Vector2i) → Vector2i`

Добавляет каждый компонент [Vector2i](type-Vector2i.md) к компонентам указанного [Vector2i](type-Vector2i.md).


```
print(Vector2i(10, 20) + Vector2i(3, 4)) # Prints (13, 24)
```

<a id="entry-de267fb2baaa42"></a>

### `operator -(right: Vector2i) → Vector2i`

Вычитает каждый компонент [Vector2i](type-Vector2i.md) из компонентов заданного [Vector2i](type-Vector2i.md).


```
print(Vector2i(10, 20) - Vector2i(3, 4)) # Prints (7, 16)
```

<a id="entry-ea3aeb88109f20"></a>

### `operator /(right: Vector2i) → Vector2i`

Делит каждый компонент [Vector2i](type-Vector2i.md) на компоненты заданного [Vector2i](type-Vector2i.md).


```
print(Vector2i(10, 20) / Vector2i(2, 5)) # Prints (5, 4)
```

<a id="entry-72bf4696174a7d"></a>

### `operator /(right: float) → Vector2`

Делит каждый компонент [Vector2i](type-Vector2i.md) на заданное значение [float](type-float.md). Возвращает [Vector2](type-Vector2.md).


```
print(Vector2i(1, 2) / 2.5) # Выводит (0.4, 0.8)
```

<a id="entry-f480775ec703f1"></a>

### `operator /(right: int) → Vector2i`

Делит каждый компонент [Vector2i](type-Vector2i.md) на заданное [int](type-int.md).

<a id="entry-f15cd68472ae7b"></a>

### `operator <(right: Vector2i) → bool`

Сравнивает два вектора [Vector2i](type-Vector2i.md), сначала проверяя, меньше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.

<a id="entry-5296efa9782339"></a>

### `operator <=(right: Vector2i) → bool`

Сравнивает два вектора [Vector2i](type-Vector2i.md), сначала проверяя, меньше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.

<a id="entry-6fa443ed2b5b2c"></a>

### `operator ==(right: Vector2i) → bool`

Возвращает `true` если векторы равны.

<a id="entry-012b3130c06ed8"></a>

### `operator >(right: Vector2i) → bool`

Сравнивает два вектора [Vector2i](type-Vector2i.md), сначала проверяя, больше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.

<a id="entry-958b0c331f32ce"></a>

### `operator >=(right: Vector2i) → bool`

Сравнивает два вектора [Vector2i](type-Vector2i.md), сначала проверяя, больше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов. Этот оператор полезен для сортировки векторов.

<a id="entry-f75d33922e1157"></a>

### `operator [](index: int) → int`

Доступ к компонентам вектора осуществляется с помощью их `index`. `v[0]` эквивалентно `v.x`, а `v[1]` эквивалентно `v.y`.

<a id="entry-687ca2c6f12dc8"></a>

### `operator unary+() → Vector2i`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-665fd5d7d890b9"></a>

### `operator unary-() → Vector2i`

Возвращает отрицательное значение [Vector2i](type-Vector2i.md). Это то же самое, что и запись `Vector2i(-v.x, -v.y)`. Эта операция меняет направление вектора, сохраняя ту же величину.

## Свойства

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `int` · По умолчанию `0`

X компонент вектора. Может быть доступен через индекс `[0]`.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `int` · По умолчанию `0`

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

Значение `Vector2i(0, 0)`

Нулевой вектор — вектор у которого все координаты равны `0`.

<a id="entry-4ef0f4d3e70e00"></a>

### `ONE`

Значение `Vector2i(1, 1)`

Вектор-единица — вектор у которого все координаты равны `1`.

<a id="entry-aa1d6742d8ec83"></a>

### `MIN`

Значение `Vector2i(-2147483648, -2147483648)`

Вектор Min, вектор, все компоненты которого равны `INT32_MIN`. Может использоваться как отрицательный целочисленный эквивалент `Vector2.INF`.

<a id="entry-29b0158ccfd8d0"></a>

### `MAX`

Значение `Vector2i(2147483647, 2147483647)`

Вектор Max, вектор, все компоненты которого равны `INT32_MAX`. Может использоваться как целочисленный эквивалент `Vector2.INF`.

<a id="entry-16c5413b077c36"></a>

### `LEFT`

Значение `Vector2i(-1, 0)`

Левый единичный вектор. Представляет направление влево.

<a id="entry-850826d52c74bd"></a>

### `RIGHT`

Значение `Vector2i(1, 0)`

Правый единичный вектор. Представляет направление вправо.

<a id="entry-b2212013823f56"></a>

### `UP`

Значение `Vector2i(0, -1)`

Up единичный вектор вверх. Y направлен вниз в 2D, поэтому этот вектор указывает на -Y.

<a id="entry-4046a06efc83c8"></a>

### `DOWN`

Значение `Vector2i(0, 1)`

Down - единичный вектор вниз. Y направлен вниз в 2D, поэтому этот вектор указывает на +Y.

## Реализация в исходниках

- [core/math/vector2i.cpp](../source/core/dbb3508ec722f4.html)
- [core/math/vector2i.h](../source/core/1a029c7a78d7fc.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `int`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Vector2i == Variant → bool`
- `Vector2i != Variant → bool`
- `Vector2i unary-  → Vector2i`
- `Vector2i unary+  → Vector2i`
- `Vector2i not  → bool`
- `Vector2i * int → Vector2i`
- `Vector2i / int → Vector2i`
- `Vector2i % int → Vector2i`
- `Vector2i * float → Vector2`
- `Vector2i / float → Vector2`
- `Vector2i == Vector2i → bool`
- `Vector2i != Vector2i → bool`
- `Vector2i < Vector2i → bool`
- `Vector2i <= Vector2i → bool`
- `Vector2i > Vector2i → bool`
- `Vector2i >= Vector2i → bool`
- `Vector2i + Vector2i → Vector2i`
- `Vector2i - Vector2i → Vector2i`
- `Vector2i * Vector2i → Vector2i`
- `Vector2i / Vector2i → Vector2i`
- `Vector2i % Vector2i → Vector2i`
- `Vector2i in Dictionary → bool`
- `Vector2i in Array → bool`
- Конструктор ABI №0 · `Vector2i()`
- Конструктор ABI №1 · `Vector2i(from: Vector2i)`
- Конструктор ABI №2 · `Vector2i(from: Vector2)`
- Конструктор ABI №3 · `Vector2i(x: int, y: int)`
