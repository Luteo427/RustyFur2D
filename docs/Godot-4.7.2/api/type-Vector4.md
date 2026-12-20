# Vector4

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Vector4.xml)

Четырехмерный вектор, использующий координаты с плавающей точкой.

Структура из 4 элементов, которая может использоваться для представления 4D-координат или любой другой четверки числовых значений.
Она использует координаты с плавающей точкой. По умолчанию эти значения с плавающей точкой используют 32-битную точность, в отличие от [float](type-float.md), который всегда 64-битный. Если требуется двойная точность, скомпилируйте движок с опцией `precision=double`.
См. [Vector4i](type-Vector4i.md) для его целочисленного аналога.
**Примечание:** В булевом контексте Vector4 будет оцениваться как `false`, если он равен `Vector4(0, 0, 0, 0)`. В противном случае Vector4 всегда будет оцениваться как `true`.

## Методы

<a id="entry-425dec7d5b3464"></a>

### `abs() → Vector4`

[vector4.cpp, строка 126](../source/core/9d110597809e78.html#f13)

Модификаторы `const`

Возвращает новый вектор в котором все компоненты будут абсолютными значениями (т.е положительными).

<a id="entry-c0ad71533d1a84"></a>

### `ceil() → Vector4`

[vector4.cpp, строка 138](../source/core/9d110597809e78.html#f16)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены в большую сторону (в сторону положительной бесконечности).

<a id="entry-73dd42d573ee44"></a>

### `clamp(min: Vector4, max: Vector4) → Vector4`

[vector4.cpp, строка 211](../source/core/9d110597809e78.html#f28)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-834f838a5ccc47"></a>

### `clampf(min: float, max: float) → Vector4`

[vector4.cpp, строка 219](../source/core/9d110597809e78.html#f29)

Модификаторы `const`

Возвращает новый вектор со всеми компонентами, зажатыми между `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-c11ab046e723a2"></a>

### `cubic_interpolate(b: Vector4, pre_a: Vector4, post_b: Vector4, weight: float) → Vector4`

[vector4.cpp, строка 155](../source/core/9d110597809e78.html#f19)

Модификаторы `const`

Выполняет кубическую интерполяцию между этим вектором и `b`, используя `pre_a` и `post_b` в качестве дескрипторов, и возвращает результат в позиции `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции.

<a id="entry-af08cd84ade9dd"></a>

### `cubic_interpolate_in_time(b: Vector4, pre_a: Vector4, post_b: Vector4, weight: float, b_t: float, pre_a_t: float, post_b_t: float) → Vector4`

[vector4.cpp, строка 164](../source/core/9d110597809e78.html#f20)

Модификаторы `const`

Выполняет кубическую интерполяцию между этим вектором и `b`, используя `pre_a` и `post_b` в качестве дескрипторов, и возвращает результат в позиции `weight`. `weight` находится в диапазоне от 0,0 до 1,0, представляя величину интерполяции. 
Он может выполнять более плавную интерполяцию, чем `cubic_interpolate` по значениям времени.

<a id="entry-b07c38575e24da"></a>

### `direction_to(to: Vector4) → Vector4`

[vector4.cpp, строка 120](../source/core/9d110597809e78.html#f12)

Модификаторы `const`

Возвращает нормализованный вектор, указывающий из этого вектора на `to`. Это эквивалентно использованию `(b - a).normalized()`.

<a id="entry-49f86bea295cc3"></a>

### `distance_squared_to(to: Vector4) → float`

[vector4.cpp, строка 116](../source/core/9d110597809e78.html#f11)

Модификаторы `const`

Возвращает квадрат [евклидова расстояния](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.
Этот метод работает быстрее, чем `distance_to`, поэтому предпочитайте его, если вам нужно сравнить векторы или вам нужен квадрат расстояния для какой-либо формулы.

<a id="entry-56874caf5c6096"></a>

### `distance_to(to: Vector4) → float`

[vector4.cpp, строка 112](../source/core/9d110597809e78.html#f10)

Модификаторы `const`

Возвращает [евклидово расстояние](https://en.wikipedia.org/wiki/Euclidean_distance) между этим вектором и `to`.

<a id="entry-29354d2c6f826a"></a>

### `dot(with: Vector4) → float`

[vector4.h, строка 166](../source/core/42e486fcf30339.html#f10)

Модификаторы `const`

Возвращает скалярное произведение данного вектора и `with`.

<a id="entry-dcacd90eea80fe"></a>

### `floor() → Vector4`

[vector4.cpp, строка 134](../source/core/9d110597809e78.html#f15)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены в меньшую сторону (в сторону отрицательной бесконечности).

<a id="entry-4653695883244f"></a>

### `inverse() → Vector4`

[vector4.cpp, строка 207](../source/core/9d110597809e78.html#f27)

Модификаторы `const`

Возвращает обратный вектор. Это то же самое, что `Vector4(1.0 / v.x, 1.0 / v.y, 1.0 / v.z, 1.0 / v.w)`.

<a id="entry-62c119ff68dd87"></a>

### `is_equal_approx(to: Vector4) → bool`

[vector4.cpp, строка 61](../source/core/9d110597809e78.html#f2)

Модификаторы `const`

Возвращает `true`, если этот вектор и `to` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[vector4.cpp, строка 73](../source/core/9d110597809e78.html#f5)

Модификаторы `const`

Возвращает `true`, если этот вектор конечен, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-cd7bce61a93cf2"></a>

### `is_normalized() → bool`

[vector4.cpp, строка 108](../source/core/9d110597809e78.html#f9)

Модификаторы `const`

Возвращает `true`, если вектор нормализован, т.е. его длина приблизительно равна 1.

<a id="entry-f81646a9063052"></a>

### `is_zero_approx() → bool`

[vector4.cpp, строка 69](../source/core/9d110597809e78.html#f4)

Модификаторы `const`

Возвращает `true`, если значения этого вектора приблизительно равны нулю, выполняя `@GlobalScope.is_zero_approx` для каждого компонента. 
Этот метод быстрее, чем использование `is_equal_approx` с одним значением в качестве нулевого вектора.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[vector4.cpp, строка 77](../source/core/9d110597809e78.html#f6)

Модификаторы `const` · keywords `size`

Возвращает длину (величину) данного вектора.

<a id="entry-e3e948d1f7bb9a"></a>

### `length_squared() → float`

[vector4.h, строка 170](../source/core/42e486fcf30339.html#f11)

Модификаторы `const`

Возвращает длину данного вектора в квадрате.
Этот метод выполняется быстрее, чем `length`, поэтому он предпочтительнее если вам нужно сравнить векторы или нужно расстояние в квадрате для какой-либо формулы.

<a id="entry-28078ca7b7eff4"></a>

### `lerp(to: Vector4, weight: float) → Vector4`

[vector4.cpp, строка 146](../source/core/9d110597809e78.html#f18)

Модификаторы `const` · keywords `interpolate`

Возвращает результат линейной интерполяции между данным вектором и `to` на величину `weight`. `weight` находится в диапазоне от `0.0` до `1.0`, что представляет собой величину интерполяции.

<a id="entry-e97afd80aba9c6"></a>

### `max(with: Vector4) → Vector4`

[vector4.h, строка 83](../source/core/42e486fcf30339.html#f4)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector4(maxf(x, with.x), maxf(y, with.y), maxf(z, with.z), maxf(w, with.w))`.

<a id="entry-e5ce25c447a7c1"></a>

### `max_axis_index() → int`

[vector4.cpp, строка 49](../source/core/9d110597809e78.html#f1)

Модификаторы `const`

Возвращает ось наибольшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_X`.

<a id="entry-00e1362066e572"></a>

### `maxf(with: float) → Vector4`

[vector4.h, строка 87](../source/core/42e486fcf30339.html#f5)

Модификаторы `const`

Возвращает покомпонентный максимум этого и `with`, что эквивалентно `Vector4(maxf(x, with), maxf(y, with), maxf(z, with), maxf(w, with))`.

<a id="entry-191c157956c9d6"></a>

### `min(with: Vector4) → Vector4`

[vector4.h, строка 75](../source/core/42e486fcf30339.html#f2)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентный `Vector4(minf(x, with.x), minf(y, with.y), minf(z, with.z), minf(w, with.w))`.

<a id="entry-9f9fe094468f7b"></a>

### `min_axis_index() → int`

[vector4.cpp, строка 37](../source/core/9d110597809e78.html#f0)

Модификаторы `const`

Возвращает ось наименьшего значения вектора. См. константы `AXIS_*`. Если все компоненты равны, этот метод возвращает `AXIS_W`.

<a id="entry-4770abf5c5c3f3"></a>

### `minf(with: float) → Vector4`

[vector4.h, строка 79](../source/core/42e486fcf30339.html#f3)

Модификаторы `const`

Возвращает покомпонентный минимум этого и `with`, эквивалентно `Vector4(minf(x, with), minf(y, with), minf(z, with), minf(w, with))`.

<a id="entry-9e22603243772f"></a>

### `normalized() → Vector4`

[vector4.cpp, строка 102](../source/core/9d110597809e78.html#f8)

Модификаторы `const`

Возвращает результат масштабирования вектора до единичной длины. Эквивалентно `v / v.length()`. Возвращает `(0, 0, 0, 0)`, если `v.length() == 0`. См. также `is_normalized`.
**Примечание:** Эта функция может возвращать неверные значения, если длина входного вектора близка к нулю.

<a id="entry-88bf5e0aaca34d"></a>

### `posmod(mod: float) → Vector4`

[vector4.cpp, строка 173](../source/core/9d110597809e78.html#f21)

Модификаторы `const`

Возвращает вектор, состоящий из `@GlobalScope.fposmod` компонентов этого вектора и `mod`.

<a id="entry-8676972d894c72"></a>

### `posmodv(modv: Vector4) → Vector4`

[vector4.cpp, строка 177](../source/core/9d110597809e78.html#f22)

Модификаторы `const`

Возвращает вектор, состоящий из `@GlobalScope.fposmod` компонентов этого вектора и компонентов `modv`.

<a id="entry-9bd89cc1b1fe1f"></a>

### `round() → Vector4`

[vector4.cpp, строка 142](../source/core/9d110597809e78.html#f17)

Модификаторы `const`

Возвращает новый вектор, все компоненты которого округлены до ближайшего целого числа, а половинные значения округлены от нуля.

<a id="entry-1b2fd8905ae7be"></a>

### `sign() → Vector4`

[vector4.cpp, строка 130](../source/core/9d110597809e78.html#f14)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент установлен на `1.0`, если он положительный, `-1.0`, если он отрицательный, и `0.0`, если он равен нулю. Результат идентичен вызову `@GlobalScope.sign` для каждого компонента.

<a id="entry-c1cebe39c4aaf3"></a>

### `snapped(step: Vector4) → Vector4`

[vector4.cpp, строка 195](../source/core/9d110597809e78.html#f25)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному соответствующего компонента в `step`. Это также можно использовать для округления компонентов до произвольного числа десятичных знаков.

<a id="entry-7b6c50a443cd0e"></a>

### `snappedf(step: float) → Vector4`

[vector4.cpp, строка 201](../source/core/9d110597809e78.html#f26)

Модификаторы `const`

Возвращает новый вектор, в котором каждый компонент привязан к ближайшему кратному `step`. Это также можно использовать для округления компонентов до произвольного числа десятичных знаков.

## Конструкторы

<a id="entry-c78f4037a31ef9"></a>

### `Vector4() → Vector4`

[vector4.h, строка 160](../source/core/42e486fcf30339.html#f8) · [vector4.h, строка 162](../source/core/42e486fcf30339.html#f9) · [Vector4.cs, строка 618](../source/modules/7e761a59841fa2.html#f32)

Создает инициализированный по умолчанию [Vector4](type-Vector4.md), где все компоненты установлены в `0`.

<a id="entry-1cc46f8d159b21"></a>

### `Vector4(from: Vector4) → Vector4`

[vector4.h, строка 160](../source/core/42e486fcf30339.html#f8) · [vector4.h, строка 162](../source/core/42e486fcf30339.html#f9) · [Vector4.cs, строка 618](../source/modules/7e761a59841fa2.html#f32)

Создает [Vector4](type-Vector4.md) как копию заданного [Vector4](type-Vector4.md).

<a id="entry-2e2a994471e7dd"></a>

### `Vector4(from: Vector4i) → Vector4`

[vector4.h, строка 160](../source/core/42e486fcf30339.html#f8) · [vector4.h, строка 162](../source/core/42e486fcf30339.html#f9) · [Vector4.cs, строка 618](../source/modules/7e761a59841fa2.html#f32)

Создает новый [Vector4](type-Vector4.md) из заданного [Vector4i](type-Vector4i.md).

<a id="entry-ad1ded12cdc921"></a>

### `Vector4(x: float, y: float, z: float, w: float) → Vector4`

[vector4.h, строка 160](../source/core/42e486fcf30339.html#f8) · [vector4.h, строка 162](../source/core/42e486fcf30339.html#f9) · [Vector4.cs, строка 618](../source/modules/7e761a59841fa2.html#f32)

Возвращает [Vector4](type-Vector4.md) с заданными компонентами.

## Операторы

<a id="entry-c404d77f25bd91"></a>

### `operator !=(right: Vector4) → bool`

Возвращает `true`, если векторы не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-05de85692bd947"></a>

### `operator *(right: Projection) → Vector4`

Преобразует (умножает) [Vector4](type-Vector4.md) на транспонированную заданную матрицу [Projection](type-Projection.md).
Для преобразования путем инверсии проекции `projection.inverse() * vector` можно использовать вместо этого. См. `Projection.inverse`.

<a id="entry-a469a69f745392"></a>

### `operator *(right: Vector4) → Vector4`

Умножает каждый компонент [Vector4](type-Vector4.md) на компоненты заданного [Vector4](type-Vector4.md).


```
print(Vector4(10, 20, 30, 40) * Vector4(3, 4, 5, 6)) # Выводит (30.0, 80.0, 150.0, 240.0)
```

<a id="entry-3651cff476d662"></a>

### `operator *(right: float) → Vector4`

Умножает каждый компонент [Vector4](type-Vector4.md) на заданное [float](type-float.md).


```
print(Vector4(10, 20, 30, 40) * 2) # Выводит (20.0, 40.0, 60.0, 80.0)
```

<a id="entry-413bcd714a9cda"></a>

### `operator *(right: int) → Vector4`

Умножает каждый компонент [Vector4](type-Vector4.md) на заданное [int](type-int.md).

<a id="entry-40cc7189ec736f"></a>

### `operator +(right: Vector4) → Vector4`

Добавляет каждый компонент [Vector4](type-Vector4.md) к компонентам указанного [Vector4](type-Vector4.md).


```
print(Vector4(10, 20, 30, 40) + Vector4(3, 4, 5, 6)) # Prints (13.0, 24.0, 35.0, 46.0)
```

<a id="entry-43b1664bb5d5b9"></a>

### `operator -(right: Vector4) → Vector4`

Вычитает каждый компонент [Vector4](type-Vector4.md) из компонентов заданного [Vector4](type-Vector4.md).


```
print(Vector4(10, 20, 30, 40) - Vector4(3, 4, 5, 6)) # Prints (7.0, 16.0, 25.0, 34.0)
```

<a id="entry-201794d359e9a3"></a>

### `operator /(right: Vector4) → Vector4`

Делит каждый компонент [Vector4](type-Vector4.md) на компоненты заданного [Vector4](type-Vector4.md).


```
print(Vector4(10, 20, 30, 40) / Vector4(2, 5, 3, 4)) # Prints (5.0, 4.0, 10.0, 10.0)
```

<a id="entry-57fe7741b98dd9"></a>

### `operator /(right: float) → Vector4`

Делит каждый компонент [Vector4](type-Vector4.md) на заданное [float](type-float.md).


```
print(Vector4(10, 20, 30, 40) / 2) # Prints (5.0, 10.0, 15.0, 20.0)
```

<a id="entry-0b218c6a8b3119"></a>

### `operator /(right: int) → Vector4`

Делит каждый компонент [Vector4](type-Vector4.md) на заданное [int](type-int.md).

<a id="entry-efa24f6fb66aa3"></a>

### `operator <(right: Vector4) → bool`

Сравнивает два вектора [Vector4](type-Vector4.md), сначала проверяя, меньше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN-ы.

<a id="entry-6a0016bda45052"></a>

### `operator <=(right: Vector4) → bool`

Сравнивает два вектора [Vector4](type-Vector4.md), сначала проверяя, меньше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-c937a7c8505d0b"></a>

### `operator ==(right: Vector4) → bool`

Возвращает `true`, если векторы точно равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-e6493d2fe0d28e"></a>

### `operator >(right: Vector4) → bool`

Сравнивает два вектора [Vector4](type-Vector4.md), сначала проверяя, больше ли значение X левого вектора, чем значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-c413a027484582"></a>

### `operator >=(right: Vector4) → bool`

Сравнивает два вектора [Vector4](type-Vector4.md), сначала проверяя, больше ли значение X левого вектора или равно ли ему значение X вектора `right`. Если значения X в точности равны, то он повторяет эту проверку со значениями Y двух векторов, значениями Z двух векторов, а затем со значениями W. Этот оператор полезен для сортировки векторов.
**Примечание:** Векторы с элементами `@GDScript.NAN` ведут себя не так, как другие векторы. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-803c4327690227"></a>

### `operator [](index: int) → float`

Доступ к компонентам вектора осуществляется с помощью их `index`. `v[0]` эквивалентно `v.x`, `v[1]` эквивалентно `v.y`, `v[2]` эквивалентно `v.z`, а `v[3]` эквивалентно `v.w`.

<a id="entry-1d967a622251ff"></a>

### `operator unary+() → Vector4`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-11ff014905fcf4"></a>

### `operator unary-() → Vector4`

Возвращает отрицательное значение [Vector4](type-Vector4.md). Это то же самое, что и запись `Vector4(-v.x, -v.y, -v.z, -v.w)`. Эта операция меняет направление вектора, сохраняя ту же величину. С плавающей точкой число ноль может быть как положительным, так и отрицательным.

## Свойства

<a id="entry-e9b276924cc737"></a>

### `w`

Тип `float` · По умолчанию `0.0`

Компонент вектора W. Также доступен с помощью индексной позиции `[3]`.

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

<a id="entry-d6dfdcde2890ef"></a>

### `AXIS_W`

Значение `3` · Перечисление `Axis`

Перечисленное значение для оси W. Возвращается `max_axis_index` и `min_axis_index`.

<a id="entry-8f4882e88ea3e5"></a>

### `ZERO`

Значение `Vector4(0, 0, 0, 0)`

Нулевой вектор — вектор у которого все координаты равны `0`.

<a id="entry-4ef0f4d3e70e00"></a>

### `ONE`

Значение `Vector4(1, 1, 1, 1)`

Вектор-единица — вектор у которого все координаты равны `1`.

<a id="entry-1a104678ae0ffb"></a>

### `INF`

Значение `Vector4(inf, inf, inf, inf)`

Вектор бесконечности, вектор, все компоненты которого установлены в `@GDScript.INF`.

## Реализация в исходниках

- [core/math/vector4.cpp](../source/core/9d110597809e78.html)
- [core/math/vector4.h](../source/core/42e486fcf30339.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `float`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Vector4 == Variant → bool`
- `Vector4 != Variant → bool`
- `Vector4 unary-  → Vector4`
- `Vector4 unary+  → Vector4`
- `Vector4 not  → bool`
- `Vector4 * int → Vector4`
- `Vector4 / int → Vector4`
- `Vector4 * float → Vector4`
- `Vector4 / float → Vector4`
- `Vector4 == Vector4 → bool`
- `Vector4 != Vector4 → bool`
- `Vector4 < Vector4 → bool`
- `Vector4 <= Vector4 → bool`
- `Vector4 > Vector4 → bool`
- `Vector4 >= Vector4 → bool`
- `Vector4 + Vector4 → Vector4`
- `Vector4 - Vector4 → Vector4`
- `Vector4 * Vector4 → Vector4`
- `Vector4 / Vector4 → Vector4`
- `Vector4 * Projection → Vector4`
- `Vector4 in Dictionary → bool`
- `Vector4 in Array → bool`
- `Vector4 in PackedVector4Array → bool`
- Конструктор ABI №0 · `Vector4()`
- Конструктор ABI №1 · `Vector4(from: Vector4)`
- Конструктор ABI №2 · `Vector4(from: Vector4i)`
- Конструктор ABI №3 · `Vector4(x: float, y: float, z: float, w: float)`
