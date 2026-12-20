# Vector4i

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Vector4i.xml)

Четырехмерный вектор, использующий целочисленные координаты.

Структура из 4 элементов, которая может использоваться для представления координат сетки 4D или любой другой четверки целых чисел.
Она использует целочисленные координаты и поэтому предпочтительнее [Vector4](type-Vector4.md), когда требуется точная точность. Обратите внимание, что значения ограничены 32 битами, и в отличие от [Vector4](type-Vector4.md) это нельзя настроить с помощью опции сборки движка. Используйте [int](type-int.md) или [PackedInt64Array](type-PackedInt64Array.md), если требуются 64-битные значения.
**Примечание:** В булевом контексте Vector4i будет оцениваться как `false`, если он равен `Vector4i(0, 0, 0, 0)`. В противном случае Vector4i всегда будет оцениваться как `true`.

## Методы

<a id="entry-f92b5b84063177"></a>

### `abs() → Vector4i`

[vector4i.h, строка 170](../source/core/0beef7c6ffb009.html#f13)

Модификаторы `const`

Возвращает новый вектор в котором все компоненты будут абсолютными значениями (т.е положительными).

<a id="entry-837574c83aba21"></a>

### `clamp(min: Vector4i, max: Vector4i) → Vector4i`

[vector4i.cpp, строка 60](../source/core/7ef3074715b624.html#f2)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-e18d06a2ecda83"></a>

### `clampi(min: int, max: int) → Vector4i`

[vector4i.cpp, строка 68](../source/core/7ef3074715b624.html#f3)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-f8dfb2defd53ef"></a>

### `distance_squared_to(to: Vector4i) → int`

[vector4i.h, строка 166](../source/core/0beef7c6ffb009.html#f12)

Модификаторы `const`

Возвращает квадрат [евклидова расстояния](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.
Этот метод работает быстрее, чем `distance_to`, поэтому предпочитайте его, если вам нужно сравнить векторы или вам нужен квадрат расстояния для какой-либо формулы.

<a id="entry-0b4a3d63949352"></a>

### `distance_to(to: Vector4i) → float`

[vector4i.h, строка 162](../source/core/0beef7c6ffb009.html#f11)

Модификаторы `const`

Возвращает [евклидово расстояние](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[vector4i.h, строка 158](../source/core/0beef7c6ffb009.html#f10)

Модификаторы `const` · keywords `size`

Возвращает длину (величину) данного вектора.

<a id="entry-d16d77f72f7270"></a>

### `length_squared() → int`

[vector4i.h, строка 154](../source/core/0beef7c6ffb009.html#f9)

Модификаторы `const`

Возвращает длину данного вектора в квадрате.
Этот метод выполняется быстрее, чем `length`, поэтому он предпочтительнее если вам нужно сравнить векторы или нужно расстояние в квадрате для какой-либо формулы.

<a id="entry-dd9ba2e2103569"></a>

### `max(with: Vector4i) → Vector4i`

[vector4i.h, строка 84](../source/core/0beef7c6ffb009.html#f4)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector4i(maxi(x, with.x), maxi(y, with.y), maxi(z, with.z), maxi(w, with.w))`.

<a id="entry-e5ce25c447a7c1"></a>

### `max_axis_index() → int`

[vector4i.cpp, строка 48](../source/core/7ef3074715b624.html#f1)

Модификаторы `const`

Возвращает ось наибольшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_X`.

<a id="entry-cdf4b605bafcb4"></a>

### `maxi(with: int) → Vector4i`

[vector4i.h, строка 88](../source/core/0beef7c6ffb009.html#f5)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector4i(maxi(x, with), maxi(y, with), maxi(z, with), maxi(w, with))`.

<a id="entry-efed88fe4ac28e"></a>

### `min(with: Vector4i) → Vector4i`

[vector4i.h, строка 76](../source/core/0beef7c6ffb009.html#f2)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector4i(mini(x, with.x), mini(y, with.y), mini(z, with.z), mini(w, with.w))`.

<a id="entry-9f9fe094468f7b"></a>

### `min_axis_index() → int`

[vector4i.cpp, строка 36](../source/core/7ef3074715b624.html#f0)

Модификаторы `const`

Возвращает ось наименьшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_W`.

<a id="entry-7310864bc5e252"></a>

### `mini(with: int) → Vector4i`

[vector4i.h, строка 80](../source/core/0beef7c6ffb009.html#f3)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентный `Vector4i(mini(x, with), mini(y, with), mini(z, with), mini(w, with))`.

<a id="entry-fa831d054260de"></a>

### `sign() → Vector4i`

[vector4i.h, строка 174](../source/core/0beef7c6ffb009.html#f14)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент установлен на `1`, если он положительный, `-1`, если он отрицательный, и `0`, если он равен нулю. Результат идентичен вызову `@GlobalScope.sign` для каждого компонента.

<a id="entry-9e39234e3021a8"></a>

### `snapped(step: Vector4i) → Vector4i`

[vector4i.cpp, строка 76](../source/core/7ef3074715b624.html#f4)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному соответствующего компонента в `step`.

<a id="entry-eb49f047db317d"></a>

### `snappedi(step: int) → Vector4i`

[vector4i.cpp, строка 84](../source/core/7ef3074715b624.html#f5)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному `step`.

## Конструкторы

<a id="entry-fb35a4da587d42"></a>

### `Vector4i() → Vector4i`

[vector4i.h, строка 147](../source/core/0beef7c6ffb009.html#f7) · [vector4i.h, строка 150](../source/core/0beef7c6ffb009.html#f8) · [vector4i.cpp, строка 100](../source/core/7ef3074715b624.html#f8)

Создает инициализированный по умолчанию [Vector4i](type-Vector4i.md) со всеми компонентами, установленными в `0`.

<a id="entry-ffdc895b5e5e12"></a>

### `Vector4i(from: Vector4i) → Vector4i`

[vector4i.h, строка 147](../source/core/0beef7c6ffb009.html#f7) · [vector4i.h, строка 150](../source/core/0beef7c6ffb009.html#f8) · [vector4i.cpp, строка 100](../source/core/7ef3074715b624.html#f8)

Создает [Vector4i](type-Vector4i.md) как копию заданного [Vector4i](type-Vector4i.md).

<a id="entry-3140e8de1099fd"></a>

### `Vector4i(from: Vector4) → Vector4i`

[vector4i.h, строка 147](../source/core/0beef7c6ffb009.html#f7) · [vector4i.h, строка 150](../source/core/0beef7c6ffb009.html#f8) · [vector4i.cpp, строка 100](../source/core/7ef3074715b624.html#f8)

Создает новый [Vector4i](type-Vector4i.md) из заданного [Vector4](type-Vector4.md) путем усечения дробных частей компонентов (округление в сторону нуля). Для другого поведения рассмотрите возможность передачи результата `Vector4.ceil`, `Vector4.floor` или `Vector4.round` этому конструктору.

<a id="entry-dae585c134b889"></a>

### `Vector4i(x: int, y: int, z: int, w: int) → Vector4i`

[vector4i.h, строка 147](../source/core/0beef7c6ffb009.html#f7) · [vector4i.h, строка 150](../source/core/0beef7c6ffb009.html#f8) · [vector4i.cpp, строка 100](../source/core/7ef3074715b624.html#f8)

Возвращает [Vector4i](type-Vector4i.md) с заданными компонентами.

## Операторы

<a id="entry-5204c17e08b1c0"></a>

### `operator !=(right: Vector4i) → bool`

Возвращает `true`, если векторы не равны.

<a id="entry-0833365ad3253c"></a>

### `operator %(right: Vector4i) → Vector4i`

Получает остаток каждого компонента [Vector4i](type-Vector4i.md) с компонентами заданного [Vector4i](type-Vector4i.md). Эта операция использует усеченное деление, которое часто нежелательно, поскольку оно плохо работает с отрицательными числами. Рассмотрите возможность использования `@GlobalScope.posmod` вместо этого, если вы хотите обрабатывать отрицательные числа.


```
print(Vector4i(10, -20, 30, -40) % Vector4i(7, 8, 9, 10)) # Prints (3, -4, 3, 0)
```

<a id="entry-4d68ba3d2db641"></a>

### `operator %(right: int) → Vector4i`

Получает остаток каждого компонента [Vector4i](type-Vector4i.md) с заданным [int](type-int.md). Эта операция использует усеченное деление, которое часто нежелательно, поскольку оно плохо работает с отрицательными числами. Рассмотрите возможность использования `@GlobalScope.posmod` вместо этого, если вы хотите обрабатывать отрицательные числа.


```
print(Vector4i(10, -20, 30, -40) % 7) # Prints (3, -6, 2, -5)
```

<a id="entry-b7d3ce2216e873"></a>

### `operator *(right: Vector4i) → Vector4i`

Умножает каждый компонент [Vector4i](type-Vector4i.md) на компоненты заданного [Vector4i](type-Vector4i.md).


```
print(Vector4i(10, 20, 30, 40) * Vector4i(3, 4, 5, 6)) # Выводит (30, 80, 150, 240)
```

<a id="entry-3651cff476d662"></a>

### `operator *(right: float) → Vector4`

Умножает каждый компонент [Vector4i](type-Vector4i.md) на заданный [float](type-float.md).
Возвращает значение Vector4 из-за операций с плавающей точкой.


```
print(Vector4i(10, 20, 30, 40) * 2) # Выводит (20.0, 40.0, 60.0, 80.0)
```

<a id="entry-2f6cc8732393ba"></a>

### `operator *(right: int) → Vector4i`

Умножает каждый компонент [Vector4i](type-Vector4i.md) на заданное [int](type-int.md).

<a id="entry-aa26c6ab0bb685"></a>

### `operator +(right: Vector4i) → Vector4i`

Добавляет каждый компонент [Vector4i](type-Vector4i.md) к компонентам указанного [Vector4i](type-Vector4i.md).


```
print(Vector4i(10, 20, 30, 40) + Vector4i(3, 4, 5, 6)) # Prints (13, 24, 35, 46)
```

<a id="entry-93bbf2e181ba08"></a>

### `operator -(right: Vector4i) → Vector4i`

Вычитает каждый компонент [Vector4i](type-Vector4i.md) из компонентов заданного [Vector4i](type-Vector4i.md).


```
print(Vector4i(10, 20, 30, 40) - Vector4i(3, 4, 5, 6)) # Prints (7, 16, 25, 34)
```

<a id="entry-f60ec8939bb957"></a>

### `operator /(right: Vector4i) → Vector4i`

Делит каждый компонент [Vector4i](type-Vector4i.md) на компоненты заданного [Vector4i](type-Vector4i.md).


```
print(Vector4i(10, 20, 30, 40) / Vector4i(2, 5, 3, 4)) # Prints (5, 4, 10, 10)
```

<a id="entry-57fe7741b98dd9"></a>

### `operator /(right: float) → Vector4`

Делит каждый компонент [Vector4i](type-Vector4i.md) на заданное значение [float](type-float.md).
Возвращает значение Vector4, поскольку выполняются операции с плавающей запятой.


```
print(Vector4i(1, 2, 3, 4) / 2.5) # Выводит (0.4, 0.8, 1.2, 1.6)
```

<a id="entry-f7f7b9fff6bee7"></a>

### `operator /(right: int) → Vector4i`

Делит каждый компонент [Vector4i](type-Vector4i.md) на заданное [int](type-int.md).

<a id="entry-b8ff713f378c0a"></a>

### `operator <(right: Vector4i) → bool`

Сравнивает два вектора [Vector4i](type-Vector4i.md), сначала проверяя, меньше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.

<a id="entry-85c93c9ec68830"></a>

### `operator <=(right: Vector4i) → bool`

Сравнивает два вектора [Vector4i](type-Vector4i.md), сначала проверяя, меньше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.

<a id="entry-4fe1884a089cb1"></a>

### `operator ==(right: Vector4i) → bool`

Возвращает `true`, если векторы точно равны.

<a id="entry-156ae1c3f0fb2c"></a>

### `operator >(right: Vector4i) → bool`

Сравнивает два вектора [Vector4i](type-Vector4i.md), сначала проверяя, больше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.

<a id="entry-d629901dcffa6f"></a>

### `operator >=(right: Vector4i) → bool`

Сравнивает два вектора [Vector4i](type-Vector4i.md), сначала проверяя, больше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.

<a id="entry-f75d33922e1157"></a>

### `operator [](index: int) → int`

Доступ к компонентам вектора осуществляется с помощью их `index`. `v[0]` эквивалентно `v.x`, `v[1]` эквивалентно `v.y`, `v[2]` эквивалентно `v.z`, а `v[3]` эквивалентно `v.w`.

<a id="entry-adf4d7db49856b"></a>

### `operator unary+() → Vector4i`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-7c377d73249ecf"></a>

### `operator unary-() → Vector4i`

Возвращает отрицательное значение [Vector4i](type-Vector4i.md). Это то же самое, что и запись `Vector4i(-v.x, -v.y, -v.z, -v.w)`. Эта операция меняет направление вектора, сохраняя ту же величину.

## Свойства

<a id="entry-e9b276924cc737"></a>

### `w`

Тип `int` · По умолчанию `0`

Компонент вектора W. Также доступен с помощью индексной позиции `[3]`.

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `int` · По умолчанию `0`

X компонент вектора. Может быть доступен через индекс `[0]`.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `int` · По умолчанию `0`

Y компонент вектора. Может быть доступен через индекс `[1]`.

<a id="entry-6b59cbd3bf72d9"></a>

### `z`

Тип `int` · По умолчанию `0`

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

<a id="entry-d6dfdcde2890ef"></a>

### `AXIS_W`

Значение `3` · Перечисление `Axis`

Перечисленное значение для оси W. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-8f4882e88ea3e5"></a>

### `ZERO`

Значение `Vector4i(0, 0, 0, 0)`

Нулевой вектор — вектор у которого все координаты равны `0`.

<a id="entry-4ef0f4d3e70e00"></a>

### `ONE`

Значение `Vector4i(1, 1, 1, 1)`

Вектор-единица — вектор у которого все координаты равны `1`.

<a id="entry-aa1d6742d8ec83"></a>

### `MIN`

Значение `Vector4i(-2147483648, -2147483648, -2147483648, -2147483648)`

Вектор Min - вектор, все компоненты которого равны `INT32_MIN`. Может использоваться как отрицательный целочисленный эквивалент `Vector4.INF`.

<a id="entry-29b0158ccfd8d0"></a>

### `MAX`

Значение `Vector4i(2147483647, 2147483647, 2147483647, 2147483647)`

Вектор Max - вектор, все компоненты которого равны `INT32_MAX`. Может использоваться как целочисленный эквивалент `Vector4.INF`.

## Реализация в исходниках

- [core/math/vector4i.cpp](../source/core/7ef3074715b624.html)
- [core/math/vector4i.h](../source/core/0beef7c6ffb009.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `int`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Vector4i == Variant → bool`
- `Vector4i != Variant → bool`
- `Vector4i unary-  → Vector4i`
- `Vector4i unary+  → Vector4i`
- `Vector4i not  → bool`
- `Vector4i * int → Vector4i`
- `Vector4i / int → Vector4i`
- `Vector4i % int → Vector4i`
- `Vector4i * float → Vector4`
- `Vector4i / float → Vector4`
- `Vector4i == Vector4i → bool`
- `Vector4i != Vector4i → bool`
- `Vector4i < Vector4i → bool`
- `Vector4i <= Vector4i → bool`
- `Vector4i > Vector4i → bool`
- `Vector4i >= Vector4i → bool`
- `Vector4i + Vector4i → Vector4i`
- `Vector4i - Vector4i → Vector4i`
- `Vector4i * Vector4i → Vector4i`
- `Vector4i / Vector4i → Vector4i`
- `Vector4i % Vector4i → Vector4i`
- `Vector4i in Dictionary → bool`
- `Vector4i in Array → bool`
- Конструктор ABI №0 · `Vector4i()`
- Конструктор ABI №1 · `Vector4i(from: Vector4i)`
- Конструктор ABI №2 · `Vector4i(from: Vector4)`
- Конструктор ABI №3 · `Vector4i(x: int, y: int, z: int, w: int)`
