# int

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/int.xml)

Встроенный тип для целых чисел.

Знаковый 64-битный целочисленный тип. Это означает, что он может принимать значения от `-2^63` до `2^63 - 1`, т.е. от `-9223372036854775808` до `9223372036854775807`. При выходе за эти границы произойдет циклический возврат.
[int](type-int.md)-ы могут быть автоматически преобразованы в [float](type-float.md)-ы при необходимости, например, при передаче их в качестве аргументов в функциях. [float](type-float.md) будет максимально близок к исходному целому числу.
Аналогично, [float](type-float.md)-ы можно автоматически преобразовать в [int](type-int.md)-ы. Это усечет [float](type-float.md), отбросив все после плавающей точки.
**Примечание:** В булевом контексте [int](type-int.md) будет оцениваться как `false`, если он равен `0`, и как `true` в противном случае.



```gdscript
var x: int = 1 # х равен 1
x = 4.2 # x равен 4, потому что 4.2 усекается
var max_int = 9223372036854775807 # Наибольшее значение, которое может хранить int
max_int += 1 # max_int равен -9223372036854775808, потому что он обернулся вокруг
```




```csharp
int x = 1; // x равен 1
x = (int)4.2; // x равен 4, потому что 4.2 усекается
// Ниже мы используем long, поскольку int в GDScript является 64-битным, а int в C# — 32-битным.
long maxLong = 9223372036854775807; // Наибольшее значение, которое может храниться в long
maxLong++; // maxLong равен now -9223372036854775808, потому что он обернулся.

// Альтернативой может служить 32-битный тип int в C#, имеющий меньшее максимальное значение.
int maxInt = 2147483647; // Наибольшее значение, которое может хранить int
maxInt++; // maxInt теперь равен -2147483648, потому что он был перенесен
```



Вы можете использовать литерал `0b` для двоичного представления, литерал `0x` для шестнадцатеричного представления и символ `_` для разделения длинных чисел и улучшения читаемости.



```gdscript
var x = 0b1001 # x равен 9
var y = 0xF5 # y равен 245
var z = 10_000_000 # z равен 10000000
```




```csharp
int x = 0b1001; // x равен 9
int y = 0xF5; // y равен 245
int z = 10_000_000; // z равен 10000000
```

## Конструкторы

<a id="entry-19b45496651cd8"></a>

### `int() → int`

Создает [int](type-int.md), установленный на `0`.

<a id="entry-6bb5353bc967f5"></a>

### `int(from: int) → int`

Создает [int](type-int.md) как копию заданного [int](type-int.md).

<a id="entry-4015b9196dc027"></a>

### `int(from: String) → int`

Создает новый [int](type-int.md) из [String](type-String.md) по тем же правилам, что и `String.to_int`.

<a id="entry-371e4530ef6f44"></a>

### `int(from: bool) → int`

Создает новый [int](type-int.md) из [bool](type-bool.md). `true` преобразуется в `1`, а `false` преобразуется в `0`.

<a id="entry-8388aa145c2c5e"></a>

### `int(from: float) → int`

Конструирует новый [int](type-int.md) из [float](type-float.md). Это обрежет [float](type-float.md), отбросив все, что находится после плавающей точки.

## Операторы

<a id="entry-16aad7b68041d7"></a>

### `operator !=(right: float) → bool`

Возвращает `true`, если [int](type-int.md) не эквивалентно [float](type-float.md).

<a id="entry-83cb512701ac18"></a>

### `operator !=(right: int) → bool`

Возвращает `true`, если [int](type-int.md)-ы не равны.

<a id="entry-16526a623dfe95"></a>

### `operator %(right: int) → int`

Возвращает остаток после деления двух [int](type-int.md). Использует усеченное деление, которое возвращает отрицательное число, если делимое отрицательно. Если это нежелательно, рассмотрите возможность использования `@GlobalScope.posmod`.


```
print(6 % 2) # Prints 0
print(11 % 4) # Prints 3
print(-5 % 3) # Prints -2
```

<a id="entry-794895024b3a24"></a>

### `operator &(right: int) → int`

Выполняет побитовую операцию `AND`.


```
print(0b1100 & 0b1010) # Печатает 8 (двоичное 1000)
```


Это полезно для извлечения двоичных флагов из переменной.


```
var flags = 0b101
# Проверьте, включен ли первый или второй бит.
if flags & 0b011:
	do_stuff() # Эта линия будет работать.
```

<a id="entry-c3a72e4b0e1ba4"></a>

### `operator *(right: Color) → Color`

Умножает каждый компонент [Color](type-Color.md) на [int](type-int.md).

<a id="entry-865d048d0d9be8"></a>

### `operator *(right: Quaternion) → Quaternion`

Умножает каждый компонент [Quaternion](type-Quaternion.md) на [int](type-int.md). Эта операция сама по себе не имеет смысла, но ее можно использовать как часть большего выражения.

<a id="entry-95cbe0fc234a81"></a>

### `operator *(right: Vector2) → Vector2`

Умножает каждый компонент [Vector2](type-Vector2.md) на [int](type-int.md).


```
print(2 * Vector2(1, 4)) # Выводит (2, 8)
```

<a id="entry-ca81df85cbd194"></a>

### `operator *(right: Vector2i) → Vector2i`

Умножает каждый компонент [Vector2i](type-Vector2i.md) на [int](type-int.md).

<a id="entry-44578dfd0dafb8"></a>

### `operator *(right: Vector3) → Vector3`

Умножает каждый компонент [Vector3](type-Vector3.md) на [int](type-int.md).

<a id="entry-adc5ffff0f6707"></a>

### `operator *(right: Vector3i) → Vector3i`

Умножает каждый компонент [Vector3i](type-Vector3i.md) на [int](type-int.md).

<a id="entry-a469a69f745392"></a>

### `operator *(right: Vector4) → Vector4`

Умножает каждый компонент [Vector4](type-Vector4.md) на [int](type-int.md).

<a id="entry-b7d3ce2216e873"></a>

### `operator *(right: Vector4i) → Vector4i`

Умножает каждый компонент [Vector4i](type-Vector4i.md) на [int](type-int.md).

<a id="entry-3a16cefeeff07c"></a>

### `operator *(right: float) → float`

Умножает [float](type-float.md) на [int](type-int.md). Результат — [float](type-float.md).

<a id="entry-3113ff09e64c09"></a>

### `operator *(right: int) → int`

Умножает два [int](type-int.md)-а.

<a id="entry-249e98d25a722e"></a>

### `operator **(right: float) → float`

Возводит [int](type-int.md) в степень [float](type-float.md). Результат — [float](type-float.md).


```
print(2 ** 0.5) # Выводит 1.4142135623731
```

<a id="entry-2c5ed0c1904af9"></a>

### `operator **(right: int) → int`

Возводит левое [int](type-int.md) в степень правого [int](type-int.md).


```
print(3 ** 4) # Выводит 81
```

<a id="entry-e10e36ab2145c0"></a>

### `operator +(right: float) → float`

Складывает [int](type-int.md) и [float](type-float.md). Результат — [float](type-float.md).

<a id="entry-a9b67008dc8027"></a>

### `operator +(right: int) → int`

Складывает два [int](type-int.md)-а.

<a id="entry-aacc679f89b242"></a>

### `operator -(right: float) → float`

Вычитает [float](type-float.md) из [int](type-int.md). Результат — [float](type-float.md).

<a id="entry-e1cc891b1aa993"></a>

### `operator -(right: int) → int`

Вычитает два [int](type-int.md)-а.

<a id="entry-d3768a33af28f8"></a>

### `operator /(right: float) → float`

Делит [int](type-int.md) на [float](type-float.md). Результат — [float](type-float.md).


```
print(10 / 3.0) # Выводит 3.33333333333333
```

<a id="entry-3d459995d761ba"></a>

### `operator /(right: int) → int`

Делит два [int](type-int.md)-а. Результат — [int](type-int.md). Это обрежет [float](type-float.md), отбросив все после плавающей точки.


```
print(6 / 2) # Prints 3
print(5 / 3) # Prints 1
```

<a id="entry-bf9c078b038bc4"></a>

### `operator <(right: float) → bool`

Возвращает `true`, если [int](type-int.md) меньше, чем [float](type-float.md).

<a id="entry-ecd866b2601d2e"></a>

### `operator <(right: int) → bool`

Возвращает `true`, если левое [int](type-int.md) меньше правого [int](type-int.md).

<a id="entry-58c71bf187ce56"></a>

### `operator <<(right: int) → int`

Выполняет операцию побитового сдвига влево. По сути то же самое, что и умножение на степень 2.


```
print(0b1010 << 1) # Печатает 20 (двоичное 10100)
print(0b1010 << 3) # Печатает 80 (двоичное 1010000)
```

<a id="entry-a7d5051bf577d5"></a>

### `operator <=(right: float) → bool`

Возвращает `true`, если [int](type-int.md) меньше или равно [float](type-float.md).

<a id="entry-220a075464fd8e"></a>

### `operator <=(right: int) → bool`

Возвращает `true`, если левое [int](type-int.md) меньше или равно правому [int](type-int.md).

<a id="entry-a9ed8a87bd65d8"></a>

### `operator ==(right: float) → bool`

Возвращает `true`, если [int](type-int.md) равно [float](type-float.md).

<a id="entry-1b06e72802dd47"></a>

### `operator ==(right: int) → bool`

Возвращает `true`, если два [int](type-int.md)-а равны.

<a id="entry-ea246e0d20876c"></a>

### `operator >(right: float) → bool`

Возвращает `true`, если [int](type-int.md) больше, чем [float](type-float.md).

<a id="entry-87a735e84efd38"></a>

### `operator >(right: int) → bool`

Возвращает `true`, если левое [int](type-int.md) больше правого [int](type-int.md).

<a id="entry-db0f0fd3dd934f"></a>

### `operator >=(right: float) → bool`

Возвращает `true`, если [int](type-int.md) больше или равно [float](type-float.md).

<a id="entry-3c138e4ec6085d"></a>

### `operator >=(right: int) → bool`

Возвращает `true`, если левое [int](type-int.md) больше или равно правому [int](type-int.md).

<a id="entry-8a473f51383a5c"></a>

### `operator >>(right: int) → int`

Выполняет операцию побитового сдвига вправо. По сути то же самое, что деление на степень числа 2.


```
print(0b1010 >> 1) # Печатает 5 (двоичное 101)
print(0b1010 >> 2) # Печатает 2 (двоичное 10)
```

<a id="entry-852d0132376035"></a>

### `operator ^(right: int) → int`

Выполняет побитовую операцию `XOR`.


```
print(0b1100 ^ 0b1010) # Печатает 6 (двоичное 110)
```

<a id="entry-5a1135ff16619d"></a>

### `operator unary+() → int`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-93eb8f3b9cfbf8"></a>

### `operator unary-() → int`

Возвращает отрицательное значение [int](type-int.md). Если положительное, делает число отрицательным. Если отрицательное, делает число положительным. Если ноль, ничего не делает.

<a id="entry-253604166bf474"></a>

### `operator |(right: int) → int`

Выполняет побитовую операцию `OR` .


```
print(0b1100 | 0b1010) # Печатает 14 (двоичное 1110)
```


Это полезно для хранения двоичных флагов в переменной.


```
var flags = 0
flags |= 0b101 # Включите первый и третий биты.
```

<a id="entry-03584575cf274c"></a>

### `operator ~() → int`

Выполняет побитовую операцию `NOT` над [int](type-int.md). Благодаря [2's complement](https://en.wikipedia.org/wiki/Two%27s_complement) она фактически равна `-(int + 1)`.


```
print(~4) # Prints -5
print(~(-7)) # Prints 6
```

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `int == Variant → bool`
- `int != Variant → bool`
- `int unary-  → int`
- `int unary+  → int`
- `int ~  → int`
- `int and Variant → bool`
- `int or Variant → bool`
- `int xor Variant → bool`
- `int not  → bool`
- `int and bool → bool`
- `int or bool → bool`
- `int xor bool → bool`
- `int == int → bool`
- `int != int → bool`
- `int < int → bool`
- `int <= int → bool`
- `int > int → bool`
- `int >= int → bool`
- `int + int → int`
- `int - int → int`
- `int * int → int`
- `int / int → int`
- `int % int → int`
- `int ** int → int`
- `int << int → int`
- `int >> int → int`
- `int & int → int`
- `int | int → int`
- `int ^ int → int`
- `int and int → bool`
- `int or int → bool`
- `int xor int → bool`
- `int == float → bool`
- `int != float → bool`
- `int < float → bool`
- `int <= float → bool`
- `int > float → bool`
- `int >= float → bool`
- `int + float → float`
- `int - float → float`
- `int * float → float`
- `int / float → float`
- `int ** float → float`
- `int and float → bool`
- `int or float → bool`
- `int xor float → bool`
- `int * Vector2 → Vector2`
- `int * Vector2i → Vector2i`
- `int * Vector3 → Vector3`
- `int * Vector3i → Vector3i`
- `int * Vector4 → Vector4`
- `int * Vector4i → Vector4i`
- `int * Quaternion → Quaternion`
- `int * Color → Color`
- `int and Object → bool`
- `int or Object → bool`
- `int xor Object → bool`
- `int in Dictionary → bool`
- `int in Array → bool`
- `int in PackedByteArray → bool`
- `int in PackedInt32Array → bool`
- `int in PackedInt64Array → bool`
- `int in PackedFloat32Array → bool`
- `int in PackedFloat64Array → bool`
- Конструктор ABI №0 · `int()`
- Конструктор ABI №1 · `int(from: int)`
- Конструктор ABI №2 · `int(from: float)`
- Конструктор ABI №3 · `int(from: bool)`
- Конструктор ABI №4 · `int(from: String)`
