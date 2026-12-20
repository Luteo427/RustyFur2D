# Vector3i

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Vector3i.xml)

Трехмерный вектор, использующий целочисленные координаты.

Структура из 3 элементов, которая может использоваться для представления координат сетки 3D или любого другого триплета целых чисел.
Она использует целочисленные координаты и поэтому предпочтительнее [Vector3](type-Vector3.md), когда требуется точная точность. Обратите внимание, что значения ограничены 32 битами, и в отличие от [Vector3](type-Vector3.md) это нельзя настроить с помощью опции сборки движка. Используйте [int](type-int.md) или [PackedInt64Array](type-PackedInt64Array.md), если требуются 64-битные значения.
**Примечание:** В булевом контексте Vector3i будет оцениваться как `false`, если он равен `Vector3i(0, 0, 0)`. В противном случае Vector3i всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)
- [3Blue1Brown Essence of Linear Algebra](https://www.youtube.com/playlist?list=PLZHQObOWTQDPD3MizzM2xVFitgF8hE_ab)

## Методы

<a id="entry-6e46a210844181"></a>

### `abs() → Vector3i`

[vector3i.h, строка 172](../source/core/e4199240f73c9b.html#f11)

Модификаторы `const`

Возвращает новый вектор в котором все компоненты будут абсолютными значениями (т.е положительными).

<a id="entry-2ea0968742efb7"></a>

### `clamp(min: Vector3i, max: Vector3i) → Vector3i`

[vector3i.cpp, строка 44](../source/core/94017480434e2b.html#f2)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-3df6aca766a845"></a>

### `clampi(min: int, max: int) → Vector3i`

[vector3i.cpp, строка 51](../source/core/94017480434e2b.html#f3)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-e409b4f92bc249"></a>

### `distance_squared_to(to: Vector3i) → int`

[vector3i.h, строка 184](../source/core/e4199240f73c9b.html#f14)

Модификаторы `const`

Возвращает квадрат [евклидова расстояния](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.
Этот метод работает быстрее, чем `distance_to`, поэтому предпочитайте его, если вам нужно сравнить векторы или вам нужен квадрат расстояния для какой-либо формулы.

<a id="entry-26154c6bbda12f"></a>

### `distance_to(to: Vector3i) → float`

[vector3i.h, строка 180](../source/core/e4199240f73c9b.html#f13)

Модификаторы `const`

Возвращает [евклидово расстояние](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[vector3i.h, строка 168](../source/core/e4199240f73c9b.html#f10)

Модификаторы `const` · keywords `size`

Возвращает длину (величину) данного вектора.

<a id="entry-d16d77f72f7270"></a>

### `length_squared() → int`

[vector3i.h, строка 164](../source/core/e4199240f73c9b.html#f9)

Модификаторы `const`

Возвращает длину данного вектора в квадрате.
Этот метод выполняется быстрее, чем `length`, поэтому он предпочтительнее если вам нужно сравнить векторы или нужно расстояние в квадрате для какой-либо формулы.

<a id="entry-80c3c279a35b63"></a>

### `max(with: Vector3i) → Vector3i`

[vector3i.h, строка 89](../source/core/e4199240f73c9b.html#f4)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, эквивалентно `Vector3i(maxi(x, with.x), maxi(y, with.y), maxi(z, with.z))`.

<a id="entry-e5ce25c447a7c1"></a>

### `max_axis_index() → int`

[vector3i.cpp, строка 40](../source/core/94017480434e2b.html#f1)

Модификаторы `const`

Возвращает ось наибольшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_X`.

<a id="entry-fb8f424a2cf04c"></a>

### `maxi(with: int) → Vector3i`

[vector3i.h, строка 93](../source/core/e4199240f73c9b.html#f5)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector3i(maxi(x, with), maxi(y, with), maxi(z, with))`.

<a id="entry-66b4e0736e3ec1"></a>

### `min(with: Vector3i) → Vector3i`

[vector3i.h, строка 81](../source/core/e4199240f73c9b.html#f2)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector3i(mini(x, with.x), mini(y, with.y), mini(z, with.z))`.

<a id="entry-9f9fe094468f7b"></a>

### `min_axis_index() → int`

[vector3i.cpp, строка 36](../source/core/94017480434e2b.html#f0)

Модификаторы `const`

Возвращает ось наименьшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_Z`.

<a id="entry-bbfa551220daff"></a>

### `mini(with: int) → Vector3i`

[vector3i.h, строка 85](../source/core/e4199240f73c9b.html#f3)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector3i(mini(x, with), mini(y, with), mini(z, with))`.

<a id="entry-b3f48869b5fd94"></a>

### `sign() → Vector3i`

[vector3i.h, строка 176](../source/core/e4199240f73c9b.html#f12)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент установлен на `1`, если он положительный, `-1`, если он отрицательный, и `0`, если он равен нулю. Результат идентичен вызову `@GlobalScope.sign` для каждого компонента.

<a id="entry-3553812145b56c"></a>

### `snapped(step: Vector3i) → Vector3i`

[vector3i.cpp, строка 58](../source/core/94017480434e2b.html#f4)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному соответствующего компонента в `step`.

<a id="entry-3d56163705b77d"></a>

### `snappedi(step: int) → Vector3i`

[vector3i.cpp, строка 65](../source/core/94017480434e2b.html#f5)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному `step`.

## Конструкторы

<a id="entry-a6d23ff606f03d"></a>

### `Vector3i() → Vector3i`

[vector3i.h, строка 151](../source/core/e4199240f73c9b.html#f7) · [vector3i.h, строка 153](../source/core/e4199240f73c9b.html#f8)

Создает инициализированный по умолчанию [Vector3i](type-Vector3i.md) со всеми компонентами, установленными в `0`.

<a id="entry-ad55524ffc450a"></a>

### `Vector3i(from: Vector3i) → Vector3i`

[vector3i.h, строка 151](../source/core/e4199240f73c9b.html#f7) · [vector3i.h, строка 153](../source/core/e4199240f73c9b.html#f8)

Создает [Vector3i](type-Vector3i.md) как копию заданного [Vector3i](type-Vector3i.md).

<a id="entry-50667f1586c168"></a>

### `Vector3i(from: Vector3) → Vector3i`

[vector3i.h, строка 151](../source/core/e4199240f73c9b.html#f7) · [vector3i.h, строка 153](../source/core/e4199240f73c9b.html#f8)

Создает новый [Vector3i](type-Vector3i.md) из заданного [Vector3](type-Vector3.md) путем усечения дробных частей компонентов (округление в сторону нуля). Для другого поведения рассмотрите возможность передачи результата `Vector3.ceil`, `Vector3.floor` или `Vector3.round` этому конструктору.

<a id="entry-d39c29a722d333"></a>

### `Vector3i(x: int, y: int, z: int) → Vector3i`

[vector3i.h, строка 151](../source/core/e4199240f73c9b.html#f7) · [vector3i.h, строка 153](../source/core/e4199240f73c9b.html#f8)

Возвращает [Vector3i](type-Vector3i.md) с заданными компонентами.

## Операторы

<a id="entry-b9db25ad37d8aa"></a>

### `operator !=(right: Vector3i) → bool`

Возвращает `true`, если векторы не равны.

<a id="entry-3938a63e7ae715"></a>

### `operator %(right: Vector3i) → Vector3i`

Получает остаток каждого компонента [Vector3i](type-Vector3i.md) с компонентами заданного [Vector3i](type-Vector3i.md). Эта операция использует усеченное деление, которое часто нежелательно, так как оно плохо работает с отрицательными числами. Рассмотрите возможность использования `@GlobalScope.posmod` вместо этого, если вы хотите обрабатывать отрицательные числа.


```
print(Vector3i(10, -20, 30) % Vector3i(7, 8, 9)) # Prints (3, -4, 3)
```

<a id="entry-5b3595d475dc3c"></a>

### `operator %(right: int) → Vector3i`

Получает остаток каждого компонента [Vector3i](type-Vector3i.md) с заданным [int](type-int.md). Эта операция использует усеченное деление, которое часто нежелательно, поскольку оно плохо работает с отрицательными числами. Рассмотрите возможность использования `@GlobalScope.posmod` вместо этого, если вы хотите обрабатывать отрицательные числа.


```
print(Vector3i(10, -20, 30) % 7) # Prints (3, -6, 2)
```

<a id="entry-adc5ffff0f6707"></a>

### `operator *(right: Vector3i) → Vector3i`

Умножает каждый компонент [Vector3i](type-Vector3i.md) на компоненты заданного [Vector3i](type-Vector3i.md).


```
print(Vector3i(10, 20, 30) * Vector3i(3, 4, 5)) # Выводит (30, 80, 150)
```

<a id="entry-039475cc5ddcbe"></a>

### `operator *(right: float) → Vector3`

Умножает каждый компонент [Vector3i](type-Vector3i.md) на заданный [float](type-float.md). Возвращает [Vector3](type-Vector3.md).


```
print(Vector3i(10, 15, 20) * 0.9) # Выводит (9.0, 13.5, 18.0)
```

<a id="entry-25684aec8b2be5"></a>

### `operator *(right: int) → Vector3i`

Умножает каждый компонент [Vector3i](type-Vector3i.md) на заданное [int](type-int.md).

<a id="entry-ff61b4dcffccab"></a>

### `operator +(right: Vector3i) → Vector3i`

Добавляет каждый компонент [Vector3i](type-Vector3i.md) к компонентам указанного [Vector3i](type-Vector3i.md).


```
print(Vector3i(10, 20, 30) + Vector3i(3, 4, 5)) # Prints (13, 24, 35)
```

<a id="entry-32c52fee7a3de3"></a>

### `operator -(right: Vector3i) → Vector3i`

Вычитает каждый компонент [Vector3i](type-Vector3i.md) из компонентов заданного [Vector3i](type-Vector3i.md).


```
print(Vector3i(10, 20, 30) - Vector3i(3, 4, 5)) # Prints (7, 16, 25)
```

<a id="entry-e146fe44ac326f"></a>

### `operator /(right: Vector3i) → Vector3i`

Делит каждый компонент [Vector3i](type-Vector3i.md) на компоненты заданного [Vector3i](type-Vector3i.md).


```
print(Vector3i(10, 20, 30) / Vector3i(2, 5, 3)) # Prints (5, 4, 10)
```

<a id="entry-f6e77b75ea5c0d"></a>

### `operator /(right: float) → Vector3`

Делит каждый компонент [Vector3i](type-Vector3i.md) на заданное значение [float](type-float.md). Возвращает [Vector3](type-Vector3.md).


```
print(Vector3i(1, 2, 3) / 2.5) # Выводит (0.4, 0.8, 1.2)
```

<a id="entry-838c96f18bd337"></a>

### `operator /(right: int) → Vector3i`

Делит каждый компонент [Vector3i](type-Vector3i.md) на заданное [int](type-int.md).

<a id="entry-e4c7ab0029a49c"></a>

### `operator <(right: Vector3i) → bool`

Сравнивает два вектора [Vector3i](type-Vector3i.md), сначала проверяя, меньше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.

<a id="entry-124b5461d69883"></a>

### `operator <=(right: Vector3i) → bool`

Сравнивает два вектора [Vector3i](type-Vector3i.md), сначала проверяя, меньше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.

<a id="entry-6ac79c9b696c57"></a>

### `operator ==(right: Vector3i) → bool`

Возвращает `true` если векторы равны.

<a id="entry-27a0d998922a61"></a>

### `operator >(right: Vector3i) → bool`

Сравнивает два вектора [Vector3i](type-Vector3i.md), сначала проверяя, больше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.

<a id="entry-c27c2df6a6e4d0"></a>

### `operator >=(right: Vector3i) → bool`

Сравнивает два вектора [Vector3i](type-Vector3i.md), сначала проверяя, больше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, а затем со значениями Z. Этот оператор полезен для сортировки векторов.

<a id="entry-f75d33922e1157"></a>

### `operator [](index: int) → int`

Доступ к компонентам вектора осуществляется с помощью их `index`. `v[0]` эквивалентно `v.x`, `v[1]` эквивалентно `v.y`, а `v[2]` эквивалентно `v.z`.

<a id="entry-c89798144fba2a"></a>

### `operator unary+() → Vector3i`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-21a9e1fc97b427"></a>

### `operator unary-() → Vector3i`

Возвращает отрицательное значение [Vector3i](type-Vector3i.md). Это то же самое, что и запись `Vector3i(-v.x, -v.y, -v.z)`. Эта операция меняет направление вектора, сохраняя ту же величину.

## Свойства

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

<a id="entry-8f4882e88ea3e5"></a>

### `ZERO`

Значение `Vector3i(0, 0, 0)`

Нулевой вектор — вектор у которого все координаты равны `0`.

<a id="entry-4ef0f4d3e70e00"></a>

### `ONE`

Значение `Vector3i(1, 1, 1)`

Вектор-единица — вектор у которого все координаты равны `1`.

<a id="entry-aa1d6742d8ec83"></a>

### `MIN`

Значение `Vector3i(-2147483648, -2147483648, -2147483648)`

Вектор Min - вектор, все компоненты которого равны `INT32_MIN`. Может использоваться как отрицательный целочисленный эквивалент `Vector3.INF`.

<a id="entry-29b0158ccfd8d0"></a>

### `MAX`

Значение `Vector3i(2147483647, 2147483647, 2147483647)`

Вектор Max - вектор, все компоненты которого равны `INT32_MAX`. Может использоваться как целочисленный эквивалент `Vector3.INF`.

<a id="entry-16c5413b077c36"></a>

### `LEFT`

Значение `Vector3i(-1, 0, 0)`

Левый единичный вектор. Представляет локальное направление налево и глобальное направление запад.

<a id="entry-850826d52c74bd"></a>

### `RIGHT`

Значение `Vector3i(1, 0, 0)`

Правый единичный вектор. Представляет локальное направление вправо и глобальное направление на восток.

<a id="entry-b2212013823f56"></a>

### `UP`

Значение `Vector3i(0, 1, 0)`

Верхний единичный вектор.

<a id="entry-4046a06efc83c8"></a>

### `DOWN`

Значение `Vector3i(0, -1, 0)`

Нижний единичный вектор.

<a id="entry-a189050c563854"></a>

### `FORWARD`

Значение `Vector3i(0, 0, -1)`

Прямой единичный вектор. Представляет локальное направление вперед и глобальное направление на север.

<a id="entry-027ed07579ac9e"></a>

### `BACK`

Значение `Vector3i(0, 0, 1)`

Вектор единицы назад. Представляет локальное направление назад и глобальное направление юг.

## Реализация в исходниках

- [core/math/vector3i.cpp](../source/core/94017480434e2b.html)
- [core/math/vector3i.h](../source/core/e4199240f73c9b.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `int`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Vector3i == Variant → bool`
- `Vector3i != Variant → bool`
- `Vector3i unary-  → Vector3i`
- `Vector3i unary+  → Vector3i`
- `Vector3i not  → bool`
- `Vector3i * int → Vector3i`
- `Vector3i / int → Vector3i`
- `Vector3i % int → Vector3i`
- `Vector3i * float → Vector3`
- `Vector3i / float → Vector3`
- `Vector3i == Vector3i → bool`
- `Vector3i != Vector3i → bool`
- `Vector3i < Vector3i → bool`
- `Vector3i <= Vector3i → bool`
- `Vector3i > Vector3i → bool`
- `Vector3i >= Vector3i → bool`
- `Vector3i + Vector3i → Vector3i`
- `Vector3i - Vector3i → Vector3i`
- `Vector3i * Vector3i → Vector3i`
- `Vector3i / Vector3i → Vector3i`
- `Vector3i % Vector3i → Vector3i`
- `Vector3i in Dictionary → bool`
- `Vector3i in Array → bool`
- Конструктор ABI №0 · `Vector3i()`
- Конструктор ABI №1 · `Vector3i(from: Vector3i)`
- Конструктор ABI №2 · `Vector3i(from: Vector3)`
- Конструктор ABI №3 · `Vector3i(x: int, y: int, z: int)`
