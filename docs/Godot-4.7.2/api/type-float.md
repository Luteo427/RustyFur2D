# float

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/float.xml)

Встроенный тип для чисел с плавающей точкой.

Встроенный тип [float](type-float.md) — это 64-битное число с плавающей запятой двойной точности, эквивалентное `double` в C++. Этот тип имеет 14 надежных десятичных знаков точности. Максимальное значение [float](type-float.md) приблизительно равно `1.79769e308`, а минимальное — приблизительно `-1.79769e308`.
Многие методы и свойства в движке используют вместо этого 32-битные числа с плавающей запятой одинарной точности, эквивалентные `float` в C++, которые имеют 6 надежных десятичных знаков точности. Для структур данных, таких как [Vector2](type-Vector2.md) и [Vector3](type-Vector3.md), Godot по умолчанию использует 32-битные числа с плавающей запятой, но его можно изменить на использование 64-битных чисел двойной точности, если Godot скомпилирован с опцией `precision=double`.
Математические вычисления с использованием типа [float](type-float.md) не гарантируют точности и часто приводят к небольшим ошибкам. Обычно следует использовать методы `@GlobalScope.is_equal_approx` и `@GlobalScope.is_zero_approx` вместо `==` для сравнения значений [float](type-float.md) на равенство.
**Примечание:** В контексте логических значений, значение [float](type-float.md) будет оцениваться как `false`, если оно точно равно `0.0`, и как `true` в противном случае.

## Руководства

- [Wikipedia: Double-precision floating-point format](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)
- [Wikipedia: Single-precision floating-point format](https://en.wikipedia.org/wiki/Single-precision_floating-point_format)

## Конструкторы

<a id="entry-9181d27fbf7b1c"></a>

### `float() → float`

Создает инициализированное по умолчанию [float](type-float.md), установленное на `0.0`.

<a id="entry-afcf5963123418"></a>

### `float(from: float) → float`

Создает [float](type-float.md) как копию заданного [float](type-float.md).

<a id="entry-fb3c0f0fc43c9f"></a>

### `float(from: String) → float`

Преобразует [String](type-String.md) в [float](type-float.md), следуя тем же правилам, что и `String.to_float`.

<a id="entry-0cd865411f1522"></a>

### `float(from: bool) → float`

Приведите значение [bool](type-bool.md) к значению с плавающей точкой, `float(true)` будет равно 1,0, а `float(false)` будет равно 0,0.

<a id="entry-2f7592f0090d21"></a>

### `float(from: int) → float`

Приведите значение [int](type-int.md) к значению с плавающей точкой, `float(1)` будет равно `1.0`.

## Операторы

<a id="entry-16aad7b68041d7"></a>

### `operator !=(right: float) → bool`

Возвращает `true`, если два числа с плавающей точкой отличаются друг от друга.
**Примечание:** `@GDScript.NAN` ведет себя не так, как другие числа. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-83cb512701ac18"></a>

### `operator !=(right: int) → bool`

Возвращает `true`, если целое число имеет значение, отличное от плавающего.

<a id="entry-c3a72e4b0e1ba4"></a>

### `operator *(right: Color) → Color`

Умножает каждый компонент [Color](type-Color.md), включая альфа, на заданный [float](type-float.md).


```
print(1.5 * Color(0.5, 0.5, 0.5)) # Выводит (0.75, 0.75, 0.75, 1.5)
```

<a id="entry-865d048d0d9be8"></a>

### `operator *(right: Quaternion) → Quaternion`

Умножает каждый компонент [Quaternion](type-Quaternion.md) на заданный [float](type-float.md). Эта операция сама по себе не имеет смысла, но ее можно использовать как часть большего выражения.

<a id="entry-95cbe0fc234a81"></a>

### `operator *(right: Vector2) → Vector2`

Умножает каждый компонент [Vector2](type-Vector2.md) на заданный [float](type-float.md).


```
print(2.5 * Vector2(1, 3)) # Выводит (2.5, 7.5)
```

<a id="entry-9d6ddb9bb4be61"></a>

### `operator *(right: Vector2i) → Vector2`

Умножает каждый компонент [Vector2i](type-Vector2i.md) на заданный [float](type-float.md). Возвращает [Vector2](type-Vector2.md).


```
print(0.9 * Vector2i(10, 15)) # Выводит (9.0, 13.5)
```

<a id="entry-44578dfd0dafb8"></a>

### `operator *(right: Vector3) → Vector3`

Умножает каждый компонент [Vector3](type-Vector3.md) на заданное [float](type-float.md).

<a id="entry-ee107ef6b73932"></a>

### `operator *(right: Vector3i) → Vector3`

Умножает каждый компонент [Vector3i](type-Vector3i.md) на заданный [float](type-float.md). Возвращает [Vector3](type-Vector3.md).


```
print(0.9 * Vector3i(10, 15, 20)) # Выводит (9.0, 13.5, 18.0)
```

<a id="entry-a469a69f745392"></a>

### `operator *(right: Vector4) → Vector4`

Умножает каждый компонент [Vector4](type-Vector4.md) на заданное [float](type-float.md).

<a id="entry-c9ad3568e68ec8"></a>

### `operator *(right: Vector4i) → Vector4`

Умножает каждый компонент [Vector4i](type-Vector4i.md) на заданный [float](type-float.md). Возвращает [Vector4](type-Vector4.md).


```
print(0.9 * Vector4i(10, 15, 20, -10)) # Выводит (9.0, 13.5, 18.0, -9.0)
```

<a id="entry-3a16cefeeff07c"></a>

### `operator *(right: float) → float`

Умножает два числа [float](type-float.md).

<a id="entry-1e1ea0086aacda"></a>

### `operator *(right: int) → float`

Умножает [float](type-float.md) и [int](type-int.md). Результат — [float](type-float.md).

<a id="entry-249e98d25a722e"></a>

### `operator **(right: float) → float`

Возводит [float](type-float.md) в степень [float](type-float.md).


```
print(39.0625**0.25) # 2.5
```

<a id="entry-ad7f7f49ab100f"></a>

### `operator **(right: int) → float`

Возводит [float](type-float.md) в степень [int](type-int.md). Результат — [float](type-float.md).


```
print(0.9**3) # 0.729
```

<a id="entry-e10e36ab2145c0"></a>

### `operator +(right: float) → float`

Складывает два float'а.

<a id="entry-ee82a41f2dfc03"></a>

### `operator +(right: int) → float`

Складывает [float](type-float.md) и [int](type-int.md). Результат — [float](type-float.md).

<a id="entry-aacc679f89b242"></a>

### `operator -(right: float) → float`

Вычитает число с плавающей точкой из числа с плавающей точкой.

<a id="entry-65838648e63f87"></a>

### `operator -(right: int) → float`

Вычитает [int](type-int.md) из [float](type-float.md). Результат — [float](type-float.md).

<a id="entry-d3768a33af28f8"></a>

### `operator /(right: float) → float`

Делит два числа с плавающей точкой.

<a id="entry-d94c711835f798"></a>

### `operator /(right: int) → float`

Делит [float](type-float.md) на [int](type-int.md). Результат — [float](type-float.md).

<a id="entry-bf9c078b038bc4"></a>

### `operator <(right: float) → bool`

Возвращает `true`, если левое число с плавающей точкой меньше правого.
**Примечание:** `@GDScript.NAN` ведет себя не так, как другие числа. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-ecd866b2601d2e"></a>

### `operator <(right: int) → bool`

Возвращает `true`, если это [float](type-float.md) меньше указанного [int](type-int.md).

<a id="entry-a7d5051bf577d5"></a>

### `operator <=(right: float) → bool`

Возвращает `true`, если левое число с плавающей точкой меньше или равно правому.
**Примечание:** `@GDScript.NAN` ведет себя не так, как другие числа. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-220a075464fd8e"></a>

### `operator <=(right: int) → bool`

Возвращает `true`, если это [float](type-float.md) меньше или равно заданному [int](type-int.md).

<a id="entry-a9ed8a87bd65d8"></a>

### `operator ==(right: float) → bool`

Возвращает `true`, если оба числа с плавающей точкой в точности равны.
**Примечание:** Из-за ошибок точности чисел с плавающей точкой рассмотрите возможность использования `@GlobalScope.is_equal_approx` или `@GlobalScope.is_zero_approx` вместо этого, которые более надежны.
**Примечание:** `@GDScript.NAN` ведет себя не так, как другие числа. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-1b06e72802dd47"></a>

### `operator ==(right: int) → bool`

Возвращает `true`, если [float](type-float.md) и заданное [int](type-int.md) равны.

<a id="entry-ea246e0d20876c"></a>

### `operator >(right: float) → bool`

Возвращает `true`, если левое число с плавающей точкой больше правого.
**Примечание:** `@GDScript.NAN` ведет себя не так, как другие числа. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-87a735e84efd38"></a>

### `operator >(right: int) → bool`

Возвращает `true`, если это [float](type-float.md) больше указанного [int](type-int.md).

<a id="entry-db0f0fd3dd934f"></a>

### `operator >=(right: float) → bool`

Возвращает `true`, если левое число с плавающей точкой больше или равно правому.
**Примечание:** `@GDScript.NAN` ведет себя не так, как другие числа. Поэтому результаты этого оператора могут быть неточными, если включены NaN.

<a id="entry-3c138e4ec6085d"></a>

### `operator >=(right: int) → bool`

Возвращает `true`, если это [float](type-float.md) больше или равно заданному [int](type-int.md).

<a id="entry-0600fecc602534"></a>

### `operator unary+() → float`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-5064b6ca13b80a"></a>

### `operator unary-() → float`

Возвращает отрицательное значение [float](type-float.md). Если положительное, делает число отрицательным. Если отрицательное, делает число положительным. С float число ноль может быть как положительным, так и отрицательным.

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `float == Variant → bool`
- `float != Variant → bool`
- `float unary-  → float`
- `float unary+  → float`
- `float and Variant → bool`
- `float or Variant → bool`
- `float xor Variant → bool`
- `float not  → bool`
- `float and bool → bool`
- `float or bool → bool`
- `float xor bool → bool`
- `float == int → bool`
- `float != int → bool`
- `float < int → bool`
- `float <= int → bool`
- `float > int → bool`
- `float >= int → bool`
- `float + int → float`
- `float - int → float`
- `float * int → float`
- `float / int → float`
- `float ** int → float`
- `float and int → bool`
- `float or int → bool`
- `float xor int → bool`
- `float == float → bool`
- `float != float → bool`
- `float < float → bool`
- `float <= float → bool`
- `float > float → bool`
- `float >= float → bool`
- `float + float → float`
- `float - float → float`
- `float * float → float`
- `float / float → float`
- `float ** float → float`
- `float and float → bool`
- `float or float → bool`
- `float xor float → bool`
- `float * Vector2 → Vector2`
- `float * Vector2i → Vector2`
- `float * Vector3 → Vector3`
- `float * Vector3i → Vector3`
- `float * Vector4 → Vector4`
- `float * Vector4i → Vector4`
- `float * Quaternion → Quaternion`
- `float * Color → Color`
- `float and Object → bool`
- `float or Object → bool`
- `float xor Object → bool`
- `float in Dictionary → bool`
- `float in Array → bool`
- `float in PackedByteArray → bool`
- `float in PackedInt32Array → bool`
- `float in PackedInt64Array → bool`
- `float in PackedFloat32Array → bool`
- `float in PackedFloat64Array → bool`
- Конструктор ABI №0 · `float()`
- Конструктор ABI №1 · `float(from: float)`
- Конструктор ABI №2 · `float(from: int)`
- Конструктор ABI №3 · `float(from: bool)`
- Конструктор ABI №4 · `float(from: String)`
