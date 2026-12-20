# Quaternion

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Quaternion.xml)

Единичный кватернион, используемый для представления трехмерных вращений.

Встроенный тип [Variant](type-Variant.md) [Quaternion](type-Quaternion.md) — это 4D-структура данных, которая представляет вращение в виде [кватерниона соглашения Гамильтона](https://en.wikipedia.org/wiki/Quaternions_and_spatial_rotation). По сравнению с типом [Basis](type-Basis.md), который может хранить как вращение, так и масштаб, кватернионы могут хранить *только* вращение.
[Quaternion](type-Quaternion.md) состоит из 4 компонентов с плавающей точкой: `w`, `x`, `y` и `z`. Эти компоненты очень компактны в памяти, и из-за этого некоторые операции более эффективны и менее склонны вызывать ошибки с плавающей точкой. Такие методы, как `get_angle`, `get_axis` и `slerp`, быстрее своих аналогов из [Basis](type-Basis.md).
Для отличного введения в кватернионы посмотрите [это видео от 3Blue1Brown](https://www.youtube.com/watch?v=d4EgbgTm0Bg). Вам не нужно знать математику, лежащую в основе кватернионов, так как Godot предоставляет несколько вспомогательных методов, которые справляются с этим за вас. К ним относятся `slerp` и `spheric_cubic_interpolate`, а также оператор `*`.
**Примечание:** Кватернионы должны быть нормализованы перед использованием для вращения (см. `normalized`).
**Примечание:** Аналогично [Vector2](type-Vector2.md) и [Vector3](type-Vector3.md), компоненты кватерниона по умолчанию используют 32-битную точность, в отличие от [float](type-float.md), который всегда 64-битный. Если требуется двойная точность, скомпилируйте движок с опцией `precision=double`.
**Примечание:** В логическом контексте кватернион будет оцениваться как `false`, если он равен `IDENTITY`. В противном случае кватернион всегда будет оцениваться как `true`.

## Руководства

- [3Blue1Brown's video on Quaternions](https://www.youtube.com/watch?v=d4EgbgTm0Bg)
- [Online Quaternion Visualization](https://quaternions.online/)
- [Using 3D transforms](../manual/tutorials/3d/using_transforms.html#interpolating-with-quaternions)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)
- [Advanced Quaternion Visualization](https://iwatake2222.github.io/rotation_master/rotation_master.html)

## Методы

<a id="entry-d9e0851fe17a36"></a>

### `angle_to(to: Quaternion) → float`

[quaternion.cpp, строка 36](../source/core/484517e0d58146.html#f0)

Модификаторы `const`

Возвращает угол между этим кватернионом и `to`. Это величина угла, на который вам нужно повернуть, чтобы перейти от одного к другому.
**Примечание:** Величина ошибки с плавающей точкой для этого метода аномально высока, поэтому такие методы, как `is_zero_approx`, не будут работать надежно.

<a id="entry-cdd112907500be"></a>

### `dot(with: Quaternion) → float`

[quaternion.h, строка 173](../source/core/88997a7ca3757b.html#f11)

Модификаторы `const`

Возвращает скалярное произведение между этим кватернионом и `with`.
Это эквивалентно `(quat.x * with.x) + (quat.y * with.y) + (quat.z * with.z) + (quat.w * with.w)`.

<a id="entry-50d764140488b4"></a>

### `exp() → Quaternion`

[quaternion.cpp, строка 95](../source/core/484517e0d58146.html#f11)

Модификаторы `const`

Возвращает экспоненту этого кватерниона. Ось вращения результата — нормализованная ось вращения этого кватерниона, угол результата — длина векторной части этого кватерниона.

<a id="entry-6f65f8a1d67ce1"></a>

### `from_euler(euler: Vector3) → Quaternion`

[quaternion.cpp, строка 313](../source/core/484517e0d58146.html#f20)

Модификаторы `static`

Создает новый [Quaternion](type-Quaternion.md) из заданного [Vector3](type-Vector3.md), [углов Эйлера](https://en.wikipedia.org/wiki/Euler_angles) в радианах. В Godot углы Эйлера всегда используют внутренний порядок. Этот метод всегда использует внутреннюю конвенцию YXZ (`EULER_ORDER_YXZ`).

<a id="entry-41238784d999cb"></a>

### `get_angle() → float`

[quaternion.cpp, строка 284](../source/core/484517e0d58146.html#f18)

Модификаторы `const`

Возвращает угол поворота, представленный этим кватернионом.
**Примечание:** Кватернион должен быть нормализован.

<a id="entry-9e63986184bafc"></a>

### `get_axis() → Vector3`

[quaternion.cpp, строка 276](../source/core/484517e0d58146.html#f17)

Модификаторы `const`

Возвращает ось вращения, представленную этим кватернионом.

<a id="entry-439ed2f73db9b7"></a>

### `get_euler(order: int = 2) → Vector3`

[quaternion.cpp, строка 42](../source/core/484517e0d58146.html#f1)

Модификаторы `const`

Возвращает вращение этого кватерниона как [Vector3](type-Vector3.md) [углов Эйлера](https://en.wikipedia.org/wiki/Euler_angles) в радианах.
Порядок каждого последовательного вращения можно изменить с помощью `order` (см. константы `EulerOrder`). По умолчанию используется соглашение YXZ (`EULER_ORDER_YXZ`): сначала вычисляется Z (roll), затем X (pitch) и, наконец, Y (yaw). При использовании противоположного метода `from_euler` этот порядок меняется на обратный.

<a id="entry-3cb332f97db11e"></a>

### `inverse() → Quaternion`

[quaternion.cpp, строка 82](../source/core/484517e0d58146.html#f9)

Модификаторы `const`

Возвращает обратную версию этого кватерниона, инвертируя знак каждого компонента, кроме `w`.

<a id="entry-283812d828e945"></a>

### `is_equal_approx(to: Quaternion) → bool`

[quaternion.cpp, строка 49](../source/core/484517e0d58146.html#f2)

Модификаторы `const`

Возвращает `true`, если этот кватернион и `to` приблизительно равны, вызывая `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[quaternion.cpp, строка 57](../source/core/484517e0d58146.html#f4)

Модификаторы `const`

Возвращает `true`, если этот кватернион конечен, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-cd7bce61a93cf2"></a>

### `is_normalized() → bool`

[quaternion.cpp, строка 78](../source/core/484517e0d58146.html#f8)

Модификаторы `const`

Возвращает `true`, если этот кватернион нормализован. См. также `normalized`.

<a id="entry-cf123fb9b9f823"></a>

### `length() → float`

[quaternion.cpp, строка 61](../source/core/484517e0d58146.html#f5)

Модификаторы `const` · keywords `size`

Возвращает длину этого кватерниона, также называемую величиной.

<a id="entry-e3e948d1f7bb9a"></a>

### `length_squared() → float`

[quaternion.h, строка 177](../source/core/88997a7ca3757b.html#f12)

Модификаторы `const`

Возвращает длину этого кватерниона, возведенную в квадрат.
**Примечание:** Этот метод быстрее, чем `length`, поэтому предпочитайте его, если вам нужно только сравнить длины кватернионов.

<a id="entry-6bb15882faff41"></a>

### `log() → Quaternion`

[quaternion.cpp, строка 89](../source/core/484517e0d58146.html#f10)

Модификаторы `const`

Возвращает логарифм этого кватерниона. Умножает ось вращения этого кватерниона на его угол вращения и сохраняет результат в векторной части возвращаемого кватерниона (`x`, `y` и `z`). Действительная часть возвращаемого кватерниона (`w`) всегда равна `0.0`.

<a id="entry-c045a2baf32afc"></a>

### `normalized() → Quaternion`

[quaternion.cpp, строка 74](../source/core/484517e0d58146.html#f7)

Модификаторы `const`

Возвращает копию этого кватерниона, нормализованную так, что ее длина равна `1.0`. См. также `is_normalized`.

<a id="entry-46e60455c4aea9"></a>

### `slerp(to: Quaternion, weight: float) → Quaternion`

[quaternion.cpp, строка 106](../source/core/484517e0d58146.html#f12)

Модификаторы `const` · keywords `interpolate`

Выполняет сферически-линейную интерполяцию с кватернионом `to`, заданным `weight` и возвращает результат. И этот кватернион, и `to` должны быть нормализованы.

<a id="entry-d31a6cb31ecc88"></a>

### `slerpni(to: Quaternion, weight: float) → Quaternion`

[quaternion.cpp, строка 147](../source/core/484517e0d58146.html#f13)

Модификаторы `const`

Выполняет сферически-линейную интерполяцию с кватернионом `to`, заданным `weight` и возвращает результат. В отличие от `slerp`, этот метод не проверяет, является ли путь вращения меньше 90 градусов. И этот кватернион, и `to` должны быть нормализованы.

<a id="entry-f6415ffffa79e9"></a>

### `spherical_cubic_interpolate(b: Quaternion, pre_a: Quaternion, post_b: Quaternion, weight: float) → Quaternion`

[quaternion.cpp, строка 171](../source/core/484517e0d58146.html#f14)

Модификаторы `const`

Выполняет сферическую кубическую интерполяцию между кватернионами `pre_a`, данным вектором, `b` и `post_b` на заданную величину `weight`.

<a id="entry-3e132bb0bb0aca"></a>

### `spherical_cubic_interpolate_in_time(b: Quaternion, pre_a: Quaternion, post_b: Quaternion, weight: float, b_t: float, pre_a_t: float, post_b_t: float) → Quaternion`

[quaternion.cpp, строка 221](../source/core/484517e0d58146.html#f15)

Модификаторы `const`

Выполняет сферическую кубическую интерполяцию между кватернионами `pre_a`, этим вектором, `b` и `post_b` на заданную величину `weight`.
Он может выполнять более плавную интерполяцию, чем [methodspheric_cubic_interpolate] по значениям времени.

## Конструкторы

<a id="entry-3964104252aceb"></a>

### `Quaternion() → Quaternion`

[quaternion.cpp, строка 288](../source/core/484517e0d58146.html#f19) · [quaternion.h, строка 120](../source/core/88997a7ca3757b.html#f5) · [quaternion.h, строка 123](../source/core/88997a7ca3757b.html#f6) · [quaternion.h, строка 128](../source/core/88997a7ca3757b.html#f7) · [quaternion.h, строка 138](../source/core/88997a7ca3757b.html#f10) · [Quaternion.cs, строка 506](../source/modules/4d4cb24cc273ab.html#f17) · [Quaternion.cs, строка 518](../source/modules/4d4cb24cc273ab.html#f18) · [Quaternion.cs, строка 529](../source/modules/4d4cb24cc273ab.html#f19) · [Quaternion.cs, строка 559](../source/modules/4d4cb24cc273ab.html#f20)

Создает [Quaternion](type-Quaternion.md), идентичный `IDENTITY`.
**Примечание:** В C# это создает [Quaternion](type-Quaternion.md), все компоненты которого установлены в `0.0`.

<a id="entry-c2d037bdf34c97"></a>

### `Quaternion(from: Quaternion) → Quaternion`

[quaternion.cpp, строка 288](../source/core/484517e0d58146.html#f19) · [quaternion.h, строка 120](../source/core/88997a7ca3757b.html#f5) · [quaternion.h, строка 123](../source/core/88997a7ca3757b.html#f6) · [quaternion.h, строка 128](../source/core/88997a7ca3757b.html#f7) · [quaternion.h, строка 138](../source/core/88997a7ca3757b.html#f10) · [Quaternion.cs, строка 506](../source/modules/4d4cb24cc273ab.html#f17) · [Quaternion.cs, строка 518](../source/modules/4d4cb24cc273ab.html#f18) · [Quaternion.cs, строка 529](../source/modules/4d4cb24cc273ab.html#f19) · [Quaternion.cs, строка 559](../source/modules/4d4cb24cc273ab.html#f20)

Создает [Quaternion](type-Quaternion.md) как копию заданного [Quaternion](type-Quaternion.md).

<a id="entry-d305f2122b04dc"></a>

### `Quaternion(arc_from: Vector3, arc_to: Vector3) → Quaternion`

[quaternion.cpp, строка 288](../source/core/484517e0d58146.html#f19) · [quaternion.h, строка 120](../source/core/88997a7ca3757b.html#f5) · [quaternion.h, строка 123](../source/core/88997a7ca3757b.html#f6) · [quaternion.h, строка 128](../source/core/88997a7ca3757b.html#f7) · [quaternion.h, строка 138](../source/core/88997a7ca3757b.html#f10) · [Quaternion.cs, строка 506](../source/modules/4d4cb24cc273ab.html#f17) · [Quaternion.cs, строка 518](../source/modules/4d4cb24cc273ab.html#f18) · [Quaternion.cs, строка 529](../source/modules/4d4cb24cc273ab.html#f19) · [Quaternion.cs, строка 559](../source/modules/4d4cb24cc273ab.html#f20)

Создает [Quaternion](type-Quaternion.md), представляющий кратчайшую дугу между `arc_from` и `arc_to`. Их можно представить как две точки, пересекающие поверхность сферы, с радиусом `1.0`.

<a id="entry-2718071abd2d30"></a>

### `Quaternion(axis: Vector3, angle: float) → Quaternion`

[quaternion.cpp, строка 288](../source/core/484517e0d58146.html#f19) · [quaternion.h, строка 120](../source/core/88997a7ca3757b.html#f5) · [quaternion.h, строка 123](../source/core/88997a7ca3757b.html#f6) · [quaternion.h, строка 128](../source/core/88997a7ca3757b.html#f7) · [quaternion.h, строка 138](../source/core/88997a7ca3757b.html#f10) · [Quaternion.cs, строка 506](../source/modules/4d4cb24cc273ab.html#f17) · [Quaternion.cs, строка 518](../source/modules/4d4cb24cc273ab.html#f18) · [Quaternion.cs, строка 529](../source/modules/4d4cb24cc273ab.html#f19) · [Quaternion.cs, строка 559](../source/modules/4d4cb24cc273ab.html#f20)

Создает [Quaternion](type-Quaternion.md), представляющий вращение вокруг `axis` на заданный `angle` в радианах. Ось должна быть нормализованным вектором.

<a id="entry-25eac7066390f2"></a>

### `Quaternion(from: Basis) → Quaternion`

[quaternion.cpp, строка 288](../source/core/484517e0d58146.html#f19) · [quaternion.h, строка 120](../source/core/88997a7ca3757b.html#f5) · [quaternion.h, строка 123](../source/core/88997a7ca3757b.html#f6) · [quaternion.h, строка 128](../source/core/88997a7ca3757b.html#f7) · [quaternion.h, строка 138](../source/core/88997a7ca3757b.html#f10) · [Quaternion.cs, строка 506](../source/modules/4d4cb24cc273ab.html#f17) · [Quaternion.cs, строка 518](../source/modules/4d4cb24cc273ab.html#f18) · [Quaternion.cs, строка 529](../source/modules/4d4cb24cc273ab.html#f19) · [Quaternion.cs, строка 559](../source/modules/4d4cb24cc273ab.html#f20)

Создает [Quaternion](type-Quaternion.md) из заданного вращения [Basis](type-Basis.md).
Этот конструктор быстрее, чем `Basis.get_rotation_quaternion`, но заданный базис должен быть *ортонормализован* (см. `Basis.orthonormalized`). В противном случае конструктор завершается неудачей и возвращает `IDENTITY`.

<a id="entry-798f86a518e0cf"></a>

### `Quaternion(x: float, y: float, z: float, w: float) → Quaternion`

[quaternion.cpp, строка 288](../source/core/484517e0d58146.html#f19) · [quaternion.h, строка 120](../source/core/88997a7ca3757b.html#f5) · [quaternion.h, строка 123](../source/core/88997a7ca3757b.html#f6) · [quaternion.h, строка 128](../source/core/88997a7ca3757b.html#f7) · [quaternion.h, строка 138](../source/core/88997a7ca3757b.html#f10) · [Quaternion.cs, строка 506](../source/modules/4d4cb24cc273ab.html#f17) · [Quaternion.cs, строка 518](../source/modules/4d4cb24cc273ab.html#f18) · [Quaternion.cs, строка 529](../source/modules/4d4cb24cc273ab.html#f19) · [Quaternion.cs, строка 559](../source/modules/4d4cb24cc273ab.html#f20)

Создает [Quaternion](type-Quaternion.md), определенный заданными значениями.
**Примечание:** Только нормализованные кватернионы представляют вращение; если эти значения не нормализованы, новый [Quaternion](type-Quaternion.md) не будет допустимым для вращения.

## Операторы

<a id="entry-cdce3cce935c26"></a>

### `operator !=(right: Quaternion) → bool`

Возвращает `true`, если компоненты обоих кватернионов не совсем равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-865d048d0d9be8"></a>

### `operator *(right: Quaternion) → Quaternion`

Составляет (умножает) два кватерниона. Это вращает кватернион `right` (потомок) этим кватернионом (родитель).

<a id="entry-44578dfd0dafb8"></a>

### `operator *(right: Vector3) → Vector3`

Поворачивает (умножает) вектор `right` на этот кватернион, возвращая [Vector3](type-Vector3.md).

<a id="entry-5180aaf11866b0"></a>

### `operator *(right: float) → Quaternion`

Умножает каждый компонент [Quaternion](type-Quaternion.md) на правильное значение [float](type-float.md).
Эта операция сама по себе не имеет смысла, но ее можно использовать как часть большего выражения.

<a id="entry-bd6fa34130e8e2"></a>

### `operator *(right: int) → Quaternion`

Умножает каждый компонент [Quaternion](type-Quaternion.md) на правильное значение [int](type-int.md).
Эта операция сама по себе не имеет смысла, но ее можно использовать как часть более крупного выражения.

<a id="entry-b002ffef417845"></a>

### `operator +(right: Quaternion) → Quaternion`

Добавляет каждый компонент левого [Quaternion](type-Quaternion.md) к правому [Quaternion](type-Quaternion.md).
Эта операция сама по себе не имеет смысла, но ее можно использовать как часть большего выражения, например, аппроксимации промежуточного поворота между двумя соседними поворотами.

<a id="entry-e9b2cf82b2c225"></a>

### `operator -(right: Quaternion) → Quaternion`

Вычитает каждый компонент левого [Quaternion](type-Quaternion.md) из правого [Quaternion](type-Quaternion.md).
Эта операция сама по себе не имеет смысла, но ее можно использовать как часть большего выражения.

<a id="entry-a8011b17ad7bba"></a>

### `operator /(right: float) → Quaternion`

Делит каждый компонент [Quaternion](type-Quaternion.md) на правое значение [float](type-float.md).
Эта операция сама по себе не имеет смысла, но ее можно использовать как часть более крупного выражения.

<a id="entry-af26e0b08ae946"></a>

### `operator /(right: int) → Quaternion`

Делит каждый компонент [Quaternion](type-Quaternion.md) на правое значение [int](type-int.md).
Эта операция сама по себе не имеет смысла, но ее можно использовать как часть более крупного выражения.

<a id="entry-28b5a9f7289082"></a>

### `operator ==(right: Quaternion) → bool`

Возвращает `true`, если компоненты обоих кватернионов в точности равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-803c4327690227"></a>

### `operator [](index: int) → float`

Доступ к каждому компоненту этого кватерниона по их индексу.
Индекс `0` такой же, как `x`, индекс `1` такой же, как `y`, индекс `2` такой же, как `z`, а индекс `3` такой же, как `w`.

<a id="entry-e578dc30bfa8f2"></a>

### `operator unary+() → Quaternion`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-799086f1322489"></a>

### `operator unary-() → Quaternion`

Возвращает отрицательное значение [Quaternion](type-Quaternion.md). Это то же самое, что умножить все компоненты на `-1`. Эта операция приводит к кватерниону, который представляет то же вращение.

## Свойства

<a id="entry-e9b276924cc737"></a>

### `w`

Тип `float` · По умолчанию `1.0`

Компонент W кватерниона. Это «реальная» часть.
**Примечание:** Компоненты кватерниона обычно не следует изменять напрямую.

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `float` · По умолчанию `0.0`

X-компонента кватерниона. Это значение вдоль «мнимой» оси `i`.
**Примечание:** Компоненты кватерниона обычно не следует изменять напрямую.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `float` · По умолчанию `0.0`

Компонент Y кватерниона. Это значение вдоль «мнимой» оси `j`.
**Примечание:** Компоненты кватерниона обычно не следует изменять напрямую.

<a id="entry-6b59cbd3bf72d9"></a>

### `z`

Тип `float` · По умолчанию `0.0`

Z-компонента кватерниона. Это значение вдоль «мнимой» оси `k`.
**Примечание:** Компоненты кватерниона обычно не следует изменять напрямую.

## Константы и перечисления

<a id="entry-867ad049211954"></a>

### `IDENTITY`

Значение `Quaternion(0, 0, 0, 1)`

Кватернион идентичности, представляющий отсутствие вращения. Имеет такое же вращение, как и `Basis.IDENTITY`.
Если [Vector3](type-Vector3.md) вращается (умножается) на этот кватернион, он не изменяется.
**Примечание:** В GDScript эта константа эквивалентна созданию `Quaternion` без каких-либо аргументов. Ее можно использовать для того, чтобы сделать ваш код более понятным и для согласованности с C#.

## Реализация в исходниках

- [core/math/quaternion.cpp](../source/core/484517e0d58146.html)
- [core/math/quaternion.h](../source/core/88997a7ca3757b.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `float`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Quaternion == Variant → bool`
- `Quaternion != Variant → bool`
- `Quaternion unary-  → Quaternion`
- `Quaternion unary+  → Quaternion`
- `Quaternion not  → bool`
- `Quaternion * int → Quaternion`
- `Quaternion / int → Quaternion`
- `Quaternion * float → Quaternion`
- `Quaternion / float → Quaternion`
- `Quaternion * Vector3 → Vector3`
- `Quaternion == Quaternion → bool`
- `Quaternion != Quaternion → bool`
- `Quaternion + Quaternion → Quaternion`
- `Quaternion - Quaternion → Quaternion`
- `Quaternion * Quaternion → Quaternion`
- `Quaternion in Dictionary → bool`
- `Quaternion in Array → bool`
- Конструктор ABI №0 · `Quaternion()`
- Конструктор ABI №1 · `Quaternion(from: Quaternion)`
- Конструктор ABI №2 · `Quaternion(from: Basis)`
- Конструктор ABI №3 · `Quaternion(axis: Vector3, angle: float)`
- Конструктор ABI №4 · `Quaternion(arc_from: Vector3, arc_to: Vector3)`
- Конструктор ABI №5 · `Quaternion(x: float, y: float, z: float, w: float)`
