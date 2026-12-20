# @GlobalScope

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/@GlobalScope.xml)

Константы и функции глобальной области видимости.

Список глобальных областей видимости, перечисленных констант и встроенных функций. Это все, что находится в глобальных, константах, касающихся кодов ошибок, кодов клавиш, подсказок свойств и т. д.
Здесь также документируются синглтоны, поскольку к ним можно получить доступ из любой точки мира.
Информацию о записях, доступ к которым возможен только из скриптов, написанных на GDScript, см. в [@GDScript](type-@GDScript.md).

## Руководства

- [Random number generation](../manual/tutorials/math/random_number_generation.html)

## Методы

<a id="entry-aa5198340810bf"></a>

### `abs(x: Variant) → Variant`

Возвращает абсолютное значение [Variant](type-Variant.md) параметра `x` (т.е положительное значение). Поддерживаемые типы данных: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md).


```
var a = abs(-1)
# a это 1

var b = abs(-1.2)
# b это 1.2

var c = abs(Vector2(-3.5, -4))
# c это (3.5, 4)

var d = abs(Vector2i(-5, -6))
# d это (5, 6)

var e = abs(Vector3(-7, 8.5, -3.8))
# e это (7, 8.5, 3.8)

var f = abs(Vector3i(-7, -8, -9))
# f это (7, 8, 9)
```


**Примечание:** Для лучшей безопасности типов, используйте методы `absf`, `absi`, `Vector2.abs`, `Vector2i.abs`, `Vector3.abs`, `Vector3i.abs`, `Vector4.abs`, или `Vector4i.abs`.

<a id="entry-36557adb34459e"></a>

### `absf(x: float) → float`

Возвращает абсолютное значение параметра float `x` (т.е. положительное значение).


```
# a is 1.2
var a = absf(-1.2)
```

<a id="entry-c5cc57f0c56880"></a>

### `absi(x: int) → int`

Возвращает абсолютное значение параметра int `x` (т.е. положительное значение).


```
# a is 1
var a = absi(-1)
```

<a id="entry-d150030e17eb9b"></a>

### `acos(x: float) → float`

Возвращает арккосинус `x` в радианах. Используйте для получения угла косинуса `x`. `x` будет ограничено между `-1.0` и `1.0` (включительно), чтобы предотвратить возврат `acos` `@GDScript.NAN`.


```
# c равен 0,523599 или 30 градусов, если преобразовано с помощью rad_to_deg(c)
var c = acos(0.866025)
```

<a id="entry-8f749b0f2dccc4"></a>

### `acosh(x: float) → float`

Возвращает гиперболический дуговой (также называемый обратным) косинус `x`, возвращая значение в радианах. Используйте его для получения угла из косинуса угла в гиперболическом пространстве, если `x` больше или равен 1. Для значений `x` меньше 1 он вернет 0, чтобы предотвратить возврат `acosh` `@GDScript.NAN`.


```
var a = acosh(2) # Returns 1.31695789692482
cosh(a) # Returns 2

var b = acosh(-1) # Returns 0
```

<a id="entry-ac7293358879b6"></a>

### `angle_difference(from: float, to: float) → float`

Возвращает разницу между двумя углами (в радианах) в диапазоне `[-PI, +PI`. Когда `from` и `to` противоположны, возвращает `-PI`, если `from` меньше, чем `to`, или `PI` в противном случае.

<a id="entry-cfe13a40230a59"></a>

### `asin(x: float) → float`

Возвращает арксинус `x` в радианах. Используйте для получения угла синуса `x`. `x` будет ограничено между `-1.0` и `1.0` (включительно), чтобы предотвратить возврат `asin` `@GDScript.NAN`.


```
# s равен 0,523599 или 30 градусам, если преобразовано с помощью rad_to_deg(s)
var s = asin(0.5)
```

<a id="entry-b360736b8c08ee"></a>

### `asinh(x: float) → float`

Возвращает гиперболический дуговой (также называемый обратным) синус `x`, возвращая значение в радианах. Используйте его, чтобы получить угол из синуса угла в гиперболическом пространстве.


```
var a = asinh(0.9) # Returns 0.8088669356527824
sinh(a) # Returns 0.9
```

<a id="entry-d0a2e1a55a2127"></a>

### `atan(x: float) → float`

Возвращает арктангенс `x` в радианах. Используйте его для получения угла из тангенса угла в тригонометрии.
Метод не может знать, в какой квадрант должен попасть угол. Смотрите `atan2`, если у вас есть и `y`, и `x`.


```
var a = atan(0.5) # a is 0.463648
```


Если `x` находится между `-PI / 2` и `PI / 2` (включительно), `atan(tan(x))` равен `x`.

<a id="entry-77ae2d8c08cb29"></a>

### `atan2(y: float, x: float) → float`

Возвращает арктангенс `y/x` в радианах. Используйте для получения угла тангенса `y/x`. Для вычисления значения метод учитывает знак обоих аргументов, чтобы определить квадрант.
Важное примечание: по соглашению координата Y идет первой.


```
var a = atan2(0, -1) # a is 3.141593
```

<a id="entry-8543e21fcca48a"></a>

### `atanh(x: float) → float`

Возвращает тангенс гиперболической дуги (также называемой обратной) к `x`, возвращая значение в радианах. Используется для получения угла из тангенса угла в гиперболическом пространстве, если `x` находится в диапазоне от -1 до 1 (не включительно).
В математике обратный гиперболический тангенс определен только для -1 < `x` < 1 в вещественном множестве, поэтому значения, равные или меньшие -1 для `x`, возвращают отрицательные `@GDScript.INF`, а значения, равные или большие 1, возвращают положительные `@GDScript.INF`, чтобы `atanh` не возвращал `@GDScript.NAN`.


```
.
var a = atanh(0.9) # Возвращает 1.47221948958322
tanh(a) # Возвращает 0.9

var b = atanh(-2) # Возвращает -inf
tanh(b) # Возвращает -1
```

<a id="entry-24a7a578deeb1d"></a>

### `bezier_derivative(start: float, control_1: float, control_2: float, end: float, t: float) → float`

Возвращает производную при заданной `t` на одномерной [кривой Безье](https://ru.wikipedia.org/wiki/Кривая_Безье), заданной точками `control_1`, `control_2` и `end`.

<a id="entry-ff1170bdb88beb"></a>

### `bezier_interpolate(start: float, control_1: float, control_2: float, end: float, t: float) → float`

Возвращает точку в заданной точке `t` на одномерной [кривой Безье](https://ru.wikipedia.org/wiki/Кривая_Безье), определяемой заданными точками `control_1`, `control_2` и `end`.

<a id="entry-39bc31d197e59c"></a>

### `bytes_to_var(bytes: PackedByteArray) → Variant`

Декодирует байтовый массив обратно в значение [Variant](type-Variant.md), без декодирования объектов.
**Примечание:** Если вам нужна десериализация объектов, смотрите `bytes_to_var_with_objects`.

<a id="entry-405fdd13d321e0"></a>

### `bytes_to_var_with_objects(bytes: PackedByteArray) → Variant`

Декодирует массив байтов обратно в значение [Variant](type-Variant.md). Декодирование объектов разрешено.
**Предупреждение:** Десериализованный объект может содержать код, который будет выполнен. Не используйте эту опцию, если сериализованный объект получен из ненадежных источников, чтобы избежать потенциальных угроз безопасности (удаленное выполнение кода).

<a id="entry-076b53f02bfdf3"></a>

### `ceil(x: Variant) → Variant`

Округляет `x` в большую сторону (в сторону положительной бесконечности), возвращая наименьшее целое число, которое не меньше `x`. Поддерживаемые типы: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md).


```
var i = ceil(1.45) # i is 2.0
i = ceil(1.001)    # i is 2.0
```


См. также `floor`, `round`, и `snapped`.
**Примечание:** Для лучшей безопасности типов используйте `ceilf`, `ceili`, `Vector2.ceil`, `Vector3.ceil`, или `Vector4.ceil`.

<a id="entry-de3ba61e0f7fc1"></a>

### `ceilf(x: float) → float`

Округляет `x` в большую сторону (в сторону положительной бесконечности), возвращая наименьшее целое число, которое не меньше `x`.
Типобезопасная версия `ceil`, возвращающая [float](type-float.md).

<a id="entry-c32bf27a61435b"></a>

### `ceili(x: float) → int`

Округляет `x` в большую сторону (в сторону положительной бесконечности), возвращая наименьшее целое число, которое не меньше `x`.
Типобезопасная версия `ceil`, возвращающая [int](type-int.md).

<a id="entry-7425be0c6c58a6"></a>

### `clamp(value: Variant, min: Variant, max: Variant) → Variant`

Фиксирует `value`, возвращая [Variant](type-Variant.md) не меньше `min` и не больше `max`. Будут работать любые значения, которые можно сравнить с операторами «меньше» и «больше».


```
var a = clamp(-10, -1, 5)
# a is -1

var b = clamp(8.1, 0.9, 5.5)
# b is 5.5
```


**Примечание:** Для лучшей безопасности типов используйте `clampf`, `clampi`, `Vector2.clamp`, `Vector2i.clamp`, `Vector3.clamp`, `Vector3i.clamp`, `Vector4.clamp`, `Vector4i.clamp` или `Color.clamp` (в настоящее время не поддерживается этим методом).
**Примечание:** При использовании этого на векторах он *не* будет выполнять покомпонентное ограничение, а выберет `min`, если `value < min` или `max`, если `value > max`. Для выполнения покомпонентного ограничения используйте методы, перечисленные выше.

<a id="entry-515507bd6f6f5a"></a>

### `clampf(value: float, min: float, max: float) → float`

Ограничивает `value`, возвращая [float](type-float.md) не меньше `min` и не больше `max`.


```
.
var speed = 42.1
var a = clampf(speed, 1.0, 20.5) # a равен 20.5

speed = -10.0
var b = clampf(speed, -1.0, 1.0) # b равен -1.0
```

<a id="entry-acb22d4dde3638"></a>

### `clampi(value: int, min: int, max: int) → int`

Зажимает `value`, возвращая [int](type-int.md) не меньше `min` и не больше `max`.


```
.
var speed = 42
var a = clampi(speed, 1, 20) # a равно 20

speed = -10
var b = clampi(speed, -1, 1) # b равно -1
```

<a id="entry-dca64790ecf4bb"></a>

### `cos(angle_rad: float) → float`

Возвращает косинус угла `angle_rad` в радианах.


```
.
cos(PI * 2)         # Возвращает 1.0
cos(PI)             # Возвращает -1.0
cos(deg_to_rad(90)) # Возвращает 0.0
```

<a id="entry-c997708b5925ce"></a>

### `cosh(x: float) → float`

Возвращает гиперболический косинус `x` в радианах.


```
print(cosh(1)) # Выводит 1.543081
```

<a id="entry-172b9e10a4b3b9"></a>

### `cubic_interpolate(from: float, to: float, pre: float, post: float, weight: float) → float`

Кубическая интерполяция между двумя значениями по коэффициенту, определенному в `weight`, и значениями `pre` и `post`.

<a id="entry-92b0388d02bb5f"></a>

### `cubic_interpolate_angle(from: float, to: float, pre: float, post: float, weight: float) → float`

Кубическая интерполяция между двумя значениями вращения с кратчайшим путем по коэффициенту, определенному в `weight` со значениями `pre` и `post`. См. также `lerp_angle`.

<a id="entry-c462b474e33e22"></a>

### `cubic_interpolate_angle_in_time(from: float, to: float, pre: float, post: float, weight: float, to_t: float, pre_t: float, post_t: float) → float`

Кубическая интерполяция между двумя значениями вращения с кратчайшим путем по коэффициенту, определенному в `weight` со значениями `pre` и `post`. См. также `lerp_angle`.
Он может выполнять более плавную интерполяцию, чем `cubic_interpolate` по значениям времени.

<a id="entry-cdda5c8fe8fe22"></a>

### `cubic_interpolate_in_time(from: float, to: float, pre: float, post: float, weight: float, to_t: float, pre_t: float, post_t: float) → float`

Кубическая интерполяция между двумя значениями с помощью коэффициента, определенного в `weight` со значениями `pre` и `post`.
Он может выполнять более плавную интерполяцию, чем `cubic_interpolate` по значениям времени.

<a id="entry-49389141093242"></a>

### `db_to_linear(db: float) → float`

Преобразует децибелы в линейную энергию (аудио).

<a id="entry-b29254594063fa"></a>

### `deg_to_rad(deg: float) → float`

Преобразует угол, выраженный в градусах, в радианы.


```
r = deg2rad(180) # r = 3.141593
```

<a id="entry-30ad30beb6e226"></a>

### `ease(x: float, curve: float) → float`

keywords `smooth`

Возвращает "облегченное" значение `x` на основе функции облегчения, определенной с помощью `curve`. Эта функция облегчения основана на экспоненте. `curve` может быть любым числом с плавающей точкой, с определенными значениями, приводящими к следующим поведениям:


```
- Lower than -1.0 (exclusive): Ease in-out
- -1.0: Linear
- Between -1.0 and 0.0 (exclusive): Ease out-in
- 0.0: Constant
- Between 0.0 to 1.0 (exclusive): Ease out
- 1.0: Linear
- Greater than 1.0 (exclusive): Ease in
```


[ease() шпаргалка по значениям кривых](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/ease_cheatsheet.png)
См. также `smoothstep`. Если вам нужно выполнить более сложные переходы, используйте `Tween.interpolate_value`.

<a id="entry-3436d417585b77"></a>

### `error_string(error: int) → String`

Возвращает понятное человеку имя для указанного кода `Error`.


```
print(OK)                              # Выводит 0
print(error_string(OK))                # Выводит "OK"
print(error_string(ERR_BUSY))          # Выводит "Busy"
print(error_string(ERR_OUT_OF_MEMORY)) # Выводит "Out of memory"
```

<a id="entry-33e2b90c767d4b"></a>

### `exp(x: float) → float`

Естественная показательная функция. Возводит математическую константу *e* в степень `x` и возвращает ее.
*e* имеет приблизительное значение 2,71828 и может быть получено с помощью `exp(1)`.
Для возведения в степень с другими основаниями используйте method `pow`.


```
var a = exp(2) # Примерно 7.39
```

<a id="entry-592e2ed5caec11"></a>

### `floor(x: Variant) → Variant`

Округляет `x` в меньшую сторону (в сторону отрицательной бесконечности), возвращая наибольшее целое число, которое не больше `x`. Поддерживаемые типы: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md).


```
var a = floor(2.99) # a is 2.0
a = floor(-2.99)    # a is -3.0
```


См. также `ceil`, `round` и `snapped`.
**Примечание:** Для лучшей безопасности типов используйте `floorf`, `floori`, `Vector2.floor`, `Vector3.floor` или `Vector4.floor`.

<a id="entry-4f0044bfe2ceb1"></a>

### `floorf(x: float) → float`

Округляет `x` в сторону уменьшения (к отрицательной бесконечности), возвращая наибольшее целое число, которое не больше, чем `x`.
Безопасная для типов версия `floor`, возвращающая [float](type-float.md).

<a id="entry-3a1734c8da27fa"></a>

### `floori(x: float) → int`

Округляет `x` вниз (в сторону отрицательной бесконечности), возвращая наибольшее целое число, которое не больше, чем `x`.
Типобезопасная версия `floor`, возвращающая [int](type-int.md).
**Примечание:** Эта функция *не* то же самое, что `int(x)`, которая округляет до 0.

<a id="entry-ad9c6d7526ba21"></a>

### `fmod(x: float, y: float) → float`

Возвращает остаток с плавающей точкой от деления `x` на `y`, сохраняя знак `x`.


```
var remainder = fmod(7, 5.5) # остаток равен 1.5
```


Для операции целочисленного остатка используйте оператор `%`.

<a id="entry-fdc937304b8e46"></a>

### `fposmod(x: float, y: float) → float`

Возвращает модуль с плавающей точкой `x`, деленный на `y`, с одинаковой оберткой в положительных и отрицательных значениях.


```
print(" (x)  (fmod(x, 1.5))   (fposmod(x, 1.5))")
for i in 7:
	var x = i * 0.5 - 1.5
	print("%4.1f           %4.1f  | %4.1f" % [x, fmod(x, 1.5), fposmod(x, 1.5)])
```


Prints:


```
(x)  (fmod(x, 1.5))   (fposmod(x, 1.5))
-1.5           -0.0  |  0.0
-1.0           -1.0  |  0.5
-0.5           -0.5  |  1.0
 0.0            0.0  |  0.0
 0.5            0.5  |  0.5
 1.0            1.0  |  1.0
 1.5            0.0  |  0.0
```

<a id="entry-489b7c3f608aa2"></a>

### `hash(variable: Variant) → int`

Возвращает целочисленный хэш переданной `variable`.



```gdscript
print(hash("a")) # Выводит 177670
```




```csharp
GD.Print(GD.Hash("a")); // Выводит 177670
```

<a id="entry-651ba4764d0798"></a>

### `instance_from_id(instance_id: int) → Object`

Возвращает [Object](type-Object.md), соответствующий параметру `instance_id`. Все объекты имеют уникальный идентификатор (ID) экземпляра. См. также `Object.get_instance_id`.



```gdscript
var drink = "water"

func _ready():
	var id = get_instance_id()
	var instance = instance_from_id(id)
	print(instance.drink) # Выводит "water"
```




```csharp
public partial class MyNode : Node
{
	public string Drink { get; set; } = "water";

	public override void _Ready()
	{
		ulong id = GetInstanceId();
		var instance = (MyNode)InstanceFromId(Id);
		GD.Print(instance.Drink); // Выводит "water"
	}
}
```

<a id="entry-6b8f9a60069e0d"></a>

### `inverse_lerp(from: float, to: float, weight: float) → float`

keywords `interpolate`

Возвращает коэффициент интерполяции или экстраполяции с учетом диапазона, указанного в `from` и `to`, и интерполированного значения, указанного в `weight`. Возвращаемое значение будет находиться между `0.0` и `1.0`, если `weight` находится между `from` и `to` (включительно). Если `weight` находится за пределами этого диапазона, то будет возвращен коэффициент экстраполяции (возвращаемое значение меньше `0.0` или больше `1.0`). Используйте `clamp` для результата `inverse_lerp`, если это нежелательно.


```
# Коэффициент интерполяции в вызове `lerp()` ниже составляет 0,75.
var middle = lerp(20, 30, 0.75)
# средний показатель сейчас составляет 27,5.

# Теперь мы делаем вид, что забыли исходное соотношение и хотим его восстановить.
var ratio = inverse_lerp(20, 30, 27.5)
# Сейчас коэффициент составляет 0,75.
```


См. также `lerp`, который выполняет обратную операцию, и `remap` для преобразования одной непрерывной серии значений в другую.

<a id="entry-1cde7c93fa50d1"></a>

### `is_equal_approx(a: float, b: float) → bool`

keywords `roughly`

Возвращает `true`, если `a` и `b` приблизительно равны друг другу.
Здесь «приблизительно равны» означает, что `a` и `b` находятся в пределах небольшого внутреннего эпсилона друг от друга, который масштабируется с величиной чисел.
Значения бесконечности одного знака считаются равными.

<a id="entry-e3c08dc7344650"></a>

### `is_finite(x: float) → bool`

Проверяет, является ли `x` конечным значением, т. е. не является ли он `@GDScript.NAN`, положительной бесконечностью или отрицательной бесконечностью.

<a id="entry-56312a27902b8e"></a>

### `is_inf(x: float) → bool`

Возвращает `true`, если `x` равен либо положительной бесконечности, либо отрицательной бесконечности. См. также `is_finite` и `is_nan`.

<a id="entry-2cadd24ed33ccc"></a>

### `is_instance_id_valid(id: int) → bool`

Возвращает `true`, если объект, соответствующий `id`, является допустимым объектом (например, не был удален из памяти). Все объекты имеют уникальный идентификатор экземпляра.

<a id="entry-a6c30740518e7f"></a>

### `is_instance_valid(instance: Variant) → bool`

Возвращает `true`, если `instance` является допустимым объектом (например, не был удален из памяти).

<a id="entry-cf94f4808d6c28"></a>

### `is_nan(x: float) → bool`

Возвращает `true`, если `x` является NaN ("Not a Number") или является некорректным значением. Этот метод необходим, поскольку `@GDScript.NAN` не равен самому себе, что означает, что `x == NAN` нельзя использовать для проверки на NaN.

<a id="entry-b032039804a4a1"></a>

### `is_same(a: Variant, b: Variant) → bool`

Возвращает `true` для типов значений, если `a` и `b` имеют одно и то же значение. Возвращает `true` для ссылочных типов, если ссылки `a` и `b` совпадают.


```
# Vector2  это тип значения
var vec2_a = Vector2(0, 0)
var vec2_b = Vector2(0, 0)
var vec2_c = Vector2(1, 1)
is_same(vec2_a, vec2_a)  # true
is_same(vec2_a, vec2_b)  # true
is_same(vec2_a, vec2_c)  # false

# Array это ссылочный тип
var arr_a = []
var arr_b = []
is_same(arr_a, arr_a)  # true
is_same(arr_a, arr_b)  # false
```


Это [Variant](type-Variant.md) типы значений: `null`, [bool](type-bool.md), [int](type-int.md), [float](type-float.md), [String](type-String.md), [StringName](type-StringName.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md), [Rect2](type-Rect2.md), [Rect2i](type-Rect2i.md), [Transform2D](type-Transform2D.md), [Transform3D](type-Transform3D.md), [Plane](type-Plane.md), [Quaternion](type-Quaternion.md), [AABB](type-AABB.md), [Basis](type-Basis.md), [Projection](type-Projection.md), [Color](type-Color.md), [NodePath](type-NodePath.md), [RID](type-RID.md), [Callable](type-Callable.md) и [Signal](type-Signal.md).
Это [Variant](type-Variant.md) ссылочный тип: [Object](type-Object.md), [Dictionary](type-Dictionary.md), [Array](type-Array.md), [PackedByteArray](type-PackedByteArray.md), [PackedInt32Array](type-PackedInt32Array.md), [PackedInt64Array](type-PackedInt64Array.md), [PackedFloat32Array](type-PackedFloat32Array.md), [PackedFloat64Array](type-PackedFloat64Array.md), [PackedStringArray](type-PackedStringArray.md), [PackedVector2Array](type-PackedVector2Array.md), [PackedVector3Array](type-PackedVector3Array.md) и [PackedColorArray](type-PackedColorArray.md).

<a id="entry-7625c9968e6146"></a>

### `is_zero_approx(x: float) → bool`

Возвращает `true`, если `x` равен или приблизительно равен нулю. Сравнивается используя расчет допуска с небольшим внутренним эпсилон.
Эта функция работает быстрее, чем использование `is_equal_approx` с одним значением, равным нулю.

<a id="entry-4709afef40912e"></a>

### `lerp(from: Variant, to: Variant, weight: Variant) → Variant`

keywords `interpolate`

Линейно интерполирует между двумя значениями с коэффициентом, определенным в `weight`. Для выполнения интерполяции `weight` должен быть между `0.0` и `1.0` (включительно). Однако значения за пределами этого диапазона допускаются и могут использоваться для выполнения *экстраполяции*. Если это нежелательно, используйте `clampf` для ограничения `weight`.
Оба `from` и `to` должны быть одного типа. Поддерживаемые типы: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector3](type-Vector3.md), [Vector4](type-Vector4.md), [Color](type-Color.md), [Quaternion](type-Quaternion.md), [Basis](type-Basis.md), [Transform2D](type-Transform2D.md), [Transform3D](type-Transform3D.md).


```
lerp(0, 4, 0.75) # Returns 3.0
```


См. также `inverse_lerp`, который выполняет обратную операцию. Чтобы выполнить упрощенную интерполяцию с помощью `lerp`, объедините его с `ease` или `smoothstep`. См. также `remap`, чтобы сопоставить непрерывный ряд значений с другим.
**Примечание:** Для лучшей безопасности типов используйте `lerpf`, `Vector2.lerp`, `Vector3.lerp`, `Vector4.lerp`, `Color.lerp`, `Quaternion.slerp`, `Basis.slerp`, `Transform2D.interpolate_with` или `Transform3D.interpolate_with`.

<a id="entry-cd45daedf93b7a"></a>

### `lerp_angle(from: float, to: float, weight: float) → float`

keywords `interpolate`

Линейно интерполирует между двумя углами (в радианах) по значению `weight` между 0,0 и 1,0.
Аналогично `lerp`, но интерполирует правильно, когда углы огибают `@GDScript.TAU`. Чтобы выполнить упрощенную интерполяцию с `lerp_angle`, объедините его с `ease` или `smoothstep`.


```
extends Sprite
var elapsed = 0.0
func _process(delta):
	var min_angle = deg_to_rad(0.0)
	var max_angle = deg_to_rad(90.0)
	rotation = lerp_angle(min_angle, max_angle, elapsed)
	elapsed += delta
```


**Примечание:** Эта функция выполняет линейную интерполяцию по кратчайшему пути между `from` и `to`. Однако, когда эти два угла приблизительно `PI + k * TAU` друг от друга для любого целого числа `k`, неочевидно, в какую сторону они выполняют линейную интерполяцию из-за ошибок точности с плавающей точкой. Например, `lerp_angle(0, PI, weight)` выполняет линейную интерполяцию против часовой стрелки, тогда как `lerp_angle(0, PI + 5 * TAU, weight)` выполняет линейную интерполяцию по часовой стрелке.

<a id="entry-b095ef5e4d01fc"></a>

### `lerpf(from: float, to: float, weight: float) → float`

Линейно интерполирует между двумя значениями с коэффициентом, определенным в `weight`. Для выполнения интерполяции `weight` должен быть между `0.0` и `1.0` (включительно). Однако значения за пределами этого диапазона допускаются и могут использоваться для выполнения *экстраполяции*. Если это нежелательно, используйте `clampf` для результата этой функции.


```
lerpf(0, 4, 0.75) # Returns 3.0
```


См. также `inverse_lerp`, который выполняет обратную операцию. Чтобы выполнить облегченную интерполяцию с помощью `lerp`, объедините его с `ease` или `smoothstep`.

<a id="entry-6bd497eae71418"></a>

### `linear_to_db(lin: float) → float`

Преобразует линейную энергию в децибелы (аудио). Поскольку громкость обычно нелинейна, это можно использовать для реализации ползунков громкости, которые ведут себя ожидаемым образом.
**Пример:** Измените громкость главной шины с помощью узла [Slider](type-Slider.md), который находится в диапазоне от `0.0` до `1.0`:


```
AudioServer.set_bus_volume_db(AudioServer.get_bus_index("Master"), linear_to_db($Slider.value))
```

<a id="entry-b33faa76854c81"></a>

### `log(x: float) → float`

Возвращает [натуральный логарифм](https://en.wikipedia.org/wiki/Natural_logarithm) параметра `x` (основание [e](https://en.wikipedia.org/wiki/E_(mathematical_constant)), где *e* приблизительно равно 2,71828). Это время, необходимое для достижения определенного уровня непрерывного роста.
**Примечание:** Это не то же самое, что и функция "log" на большинстве калькуляторов, которая использует десятичный логарифм. Для использования десятичного логарифма используйте `log(x) / log(10)`.


```
log(10) # Возвращает 2.302585
```


**Примечание:** Логарифм `0` возвращает `-inf`, а отрицательные значения возвращают `-nan`.

<a id="entry-b7d90fb7ec4874"></a>

### `max() → Variant`

Модификаторы `vararg`

Возвращает наибольшее из указанных числовых значений. Эта функция может принимать любое количество аргументов.


```
max(1, 7, 3, -6, 5) # Возвращает 7
```


**Примечание:** При использовании этой функции для векторов она *не* вернет максимальный из компонентов, а выберет наибольшее значение, путем сравнения `x < y `. Чтобы найти максимальный из компонентов используйте `Vector2.max`, `Vector2i.max`, `Vector3.max`, `Vector3i.max`, `Vector4.max`, and `Vector4i.max`.

<a id="entry-f9ab4d9ef879d8"></a>

### `maxf(a: float, b: float) → float`

Возвращает максимальное из двух значений [float](type-float.md).


```
maxf(3.6, 24) # Возвращает 24.0
maxf(-3.99, -4) # Возвращает -3.99
```

<a id="entry-82c779b382eeeb"></a>

### `maxi(a: int, b: int) → int`

Возвращает максимальное из двух значений [int](type-int.md).


```
maxi(1, 2) # Возвращает 2
maxi(-3, -4) # Возвращает -3
```

<a id="entry-639313a749ba80"></a>

### `min() → Variant`

Модификаторы `vararg`

Возвращает наименьшее из указанных числовых значений. Эта функция может принимать любое количество аргументов.


```
min(1, 7, 3, -6, 5) # Возвращает -6
```


**Примечание:** При использовании этой функции для векторов она *не* вернет минимальный из компонентов, а выберет наименьшее значение, путем сравнения `x < y `. Чтобы найти минимальный из компонентов используйте `Vector2.min`, `Vector2i.min`, `Vector3.min`, `Vector3i.min`, `Vector4.min`, and `Vector4i.min`.

<a id="entry-3a70c7b1663ec1"></a>

### `minf(a: float, b: float) → float`

Возвращает минимум из двух значений [float](type-float.md).


```
minf(3.6, 24) # Возвращает 3.6
minf(-3.99, -4) # Возвращает -4.0
```

<a id="entry-37739e4c0eead3"></a>

### `mini(a: int, b: int) → int`

Возвращает минимальное из двух значений [int](type-int.md).


```
mini(1, 2) # Возвращает 1
mini(-3, -4) # Возвращает -4
```

<a id="entry-d49e590b1eca5b"></a>

### `move_toward(from: float, to: float, delta: float) → float`

Перемещает `from` в направлении `to` на величину `delta`. Не выйдет за пределы `to`.
Используйте отрицательное значение `delta`, чтобы переместиться.


```
move_toward(5, 10, 4) # Возвращает 9
move_toward(10, 5, 4) # Возвращает 6
move_toward(5, 10, 9) # Возвращает 10
move_toward(10, 5, -1.5) # Возвращает 11.5
```

<a id="entry-11806272fd51e5"></a>

### `nearest_po2(value: int) → int`

Возвращает наименьшую целую степень числа 2, которая больше или равна `value`.


```
nearest_po2(3) # Возвращает 4
nearest_po2(4) # Возвращает 4
nearest_po2(5) # Возвращает 8

nearest_po2(0) # Возвращает 0 (может быть неожиданным)
nearest_po2(-1) # Возвращает 0 (может быть неожиданным)
```


**Предупреждение:** Из-за своей реализации этот метод возвращает `0` вместо `1` для значений, меньших или равных `0`, за исключением `value`, являющегося наименьшим отрицательным 64-битным целым числом (`-9223372036854775808`), в этом случае `value` возвращается без изменений.

<a id="entry-1e4af2638b296a"></a>

### `pingpong(value: float, length: float) → float`

Оборачивает `value` между `0` и `length`. Если предел достигнут, следующее возвращаемое функцией значение уменьшается до стороны `0` или увеличивается до стороны `length` (как треугольная волна). Если `length` меньше нуля, оно становится положительным.


```
pingpong(-3.0, 3.0) # Возвращает 3.0
pingpong(-2.0, 3.0) # Возвращает 2.0
pingpong(-1.0, 3.0) # Возвращает 1.0
pingpong(0.0, 3.0) # Возвращает 0.0
pingpong(1.0, 3.0) # Возвращает 1.0
pingpong(2.0, 3.0) # Возвращает 2.0
pingpong(3.0, 3.0) # Возвращает 3.0
pingpong(4.0, 3.0) # Возвращает 2.0
pingpong(5.0, 3.0) # Возвращает 1.0
pingpong(6.0, 3.0) # Возвращает 0.0
```

<a id="entry-27a186a861e533"></a>

### `posmod(x: int, y: int) → int`

Возвращает целочисленный модуль `x`, деленный на `y`, который одинаково охватывает положительные и отрицательные числа.


```
print("#(i)  (i % 3)   (posmod(i, 3))")
for i in range(-3, 4):
	print("%2d       %2d  | %2d" % [i, i % 3, posmod(i, 3)])
```


Выводит:


```
(i)  (i % 3)   (posmod(i, 3))
-3        0  |  0
-2       -2  |  1
-1       -1  |  2
 0        0  |  0
 1        1  |  1
 2        2  |  2
 3        0  |  0
```

<a id="entry-2fc511b563f885"></a>

### `pow(base: float, exp: float) → float`

Возвращает результат `base`, возведенный в степень `exp`.
В GDScript это эквивалент оператора `**`.


```
pow(2, 5) # Возвращает 32.0
pow(4, 1.5) # Возвращает 8.0
```

<a id="entry-23c3bbbfca8b4e"></a>

### `print() → void`

Модификаторы `vararg`

Преобразует один или несколько аргументов любого типа в строку наилучшим возможным способом и выводит их на консоль.



```gdscript
var a = [1, 2, 3]
print("a", "b", a) # Выводит "ab[1, 2, 3]"
```




```csharp
Godot.Collections.Array a = [1, 2, 3];
GD.Print("a", "b", a); // Выводит "ab[1, 2, 3]"
```



**Примечание:** Рассмотрите возможность использования `push_error` и `push_warning` для вывода сообщений об ошибках и предупреждений вместо `print` или `print_rich`. Это отличает их от сообщений печати, используемых для отладки, а также отображает трассировку стека при выводе ошибки или предупреждения. См. также `Engine.print_to_stdout` и `ProjectSettings.application/run/disable_stdout`.

<a id="entry-ae0fff196d0021"></a>

### `print_rich() → void`

Модификаторы `vararg`

Преобразует один или несколько аргументов любого типа в строку наилучшим возможным способом и выводит их в консоль.
Поддерживаются следующие теги BBCode: `b`, `i`, `u`, `s`, `indent`, `code`, `url`, `center`, `right`, `color`, `bgcolor`, `fgcolor`.
Теги URL поддерживают только URL, заключенные в тег URL, а не URL с другим заголовком.
При печати в стандартный вывод поддерживаемое подмножество BBCode преобразуется в escape-коды ANSI для отображения эмулятором терминала. Поддержка escape-кодов ANSI различается в разных эмуляторах терминала, особенно для курсива и зачеркивания. В стандартном выводе `code` представлен тусклым текстом, но без изменения шрифта. Неподдерживаемые теги остаются как есть в стандартном выводе.



```gdscript
print_rich("[color=green][b]Hello world![/b][/color]") # Выводит "Hello world!", зеленым цветом жирным шрифтом.
```




```csharp
GD.PrintRich("[color=green][b]Hello world![/b][/color]"); // Выводит "Hello world!", зеленым цветом жирным шрифтом.
```



**Примечание:** Рассмотрите возможность использования `push_error` и `push_warning` для печати сообщений об ошибках и предупреждений вместо `print` или `print_rich`. Это отличает их от сообщений печати, используемых в целях отладки, а также отображает трассировку стека при печати ошибки или предупреждения.
**Примечание:** Вывод, отображаемый в редакторе, поддерживает кликабельные теги `[url=address]text[/url]`. Значение `address` тега `[url]` обрабатывается `OS.shell_open` при клике.

<a id="entry-7005edc2f084a4"></a>

### `print_verbose() → void`

Модификаторы `vararg`

Если включен подробный режим (`OS.is_stdout_verbose`, возвращающий `true`), преобразует один или несколько аргументов любого типа в строку наилучшим возможным способом и выводит их на консоль.

<a id="entry-528cd31ea377d7"></a>

### `printerr() → void`

Модификаторы `vararg`

Выводит один или несколько аргументов в строки наилучшим образом в стандартную строку ошибок.



```gdscript
printerr("выводит на stderr")
```




```csharp
GD.PrintErr("выводит на stderr");
```

<a id="entry-11089d74a214dc"></a>

### `printraw() → void`

Модификаторы `vararg`

Выводит один или несколько аргументов строк наилучшим образом на терминал ОС. В отличие от `print`, в конце автоматически не добавляется новая строка.
**Примечание:** Терминал ОС *не* то же самое, что и док-станция вывода редактора. Вывод, отправленный на терминал ОС, можно увидеть при запуске Godot из терминала. В Windows для этого требуется использовать исполняемый файл `console.exe`.



```gdscript
# Выводит на терминал «ABC».
printraw("A")
printraw("B")
printraw("C")
```




```csharp
// Выводит на терминал «ABC».
GD.PrintRaw("A");
GD.PrintRaw("B");
GD.PrintRaw("C");
```

<a id="entry-c62e8a20fbd41d"></a>

### `prints() → void`

Модификаторы `vararg`

Выводит один или несколько аргументов на консоль с пробелом между каждым аргументом.



```gdscript
prints("A", "B", "C") # Выводит "A B C"
```




```csharp
GD.PrintS("A", "B", "C"); // Выводит "A B C"
```

<a id="entry-81bd2ffda37c50"></a>

### `printt() → void`

Модификаторы `vararg`

Выводит на консоль один или несколько аргументов с табуляцией между каждым аргументом.



```gdscript
printt("A", "B", "C") # Выводит "A       B       C"
```




```csharp
GD.PrintT("A", "B", "C"); // Выводит "A       B       C"
```

<a id="entry-8b93d80014c699"></a>

### `push_error() → void`

Модификаторы `vararg`

Отправляет сообщение об ошибке во встроенный отладчик Godot и на терминал ОС.



```gdscript
push_error("test error") # Выводит "test error" в отладчик и терминал как ошибку.
```




```csharp
GD.PushError("test error"); // Выводит "test error" в отладчик и терминал как ошибку.
```



**Примечание:** Эта функция не приостанавливает выполнение проекта. Чтобы вывести сообщение об ошибке и приостановить выполнение проекта в отладочных сборках, используйте вместо этого `assert(false, "test error")`.

<a id="entry-33ceaa68345005"></a>

### `push_warning() → void`

Модификаторы `vararg`

Отправляет предупреждающее сообщение встроенному отладчику Godot и на терминал ОС.



```gdscript
push_warning("test warning") # Выводит "test warning" на отладчик и терминал как предупреждение.
```




```csharp
GD.PushWarning("test warning"); // Выводит "test warning" на отладчик и терминал как предупреждение.
```

<a id="entry-613051fc24df04"></a>

### `rad_to_deg(rad: float) → float`

Преобразует угол, выраженный в радианах, в градусы.


```
rad_to_deg(0.523599) # Возвращает 30
rad_to_deg(PI)       # Возвращает 180
rad_to_deg(PI * 2)   # Возвращает 360
```

<a id="entry-675c2e693e076c"></a>

### `rand_from_seed(seed: int) → PackedInt64Array`

При наличии `seed` возвращает [PackedInt64Array](type-PackedInt64Array.md) размером `2`, где его первый элемент — это рандомизированное значение [int](type-int.md), а второй элемент совпадает с `seed`. Передача одного и того же `seed` последовательно возвращает один и тот же массив.
**Примечание:** «Seed» здесь относится к внутреннему состоянию генератора псевдослучайных чисел, в настоящее время реализованного как 64-битное целое число.


```
var a = rand_from_seed(4)

print(a[0]) # Выводит 2879024997
print(a[1]) # Выводит 4
```

<a id="entry-e09fcaf7633038"></a>

### `randf() → float`

Возвращает случайное значение с плавающей точкой между `0.0` и `1.0` (включительно).



```gdscript
randf() # Возвращает, например, 0.375671
```




```csharp
GD.Randf(); // Возвращает, например, 0.375671
```

<a id="entry-bae181df69fc8b"></a>

### `randf_range(from: float, to: float) → float`

Возвращает случайное значение с плавающей точкой между `from` и `to` (включительно).



```gdscript
randf_range(0, 20.5) # Возвращает, например, 7.45315
randf_range(-10, 10) # Возвращает, например, -3.844535
```




```csharp
GD.RandRange(0.0, 20.5); // Возвращает, например, 7.45315
GD.RandRange(-10.0, 10.0); // Возвращает, например, -3.844535
```

<a id="entry-4802471f4c1859"></a>

### `randfn(mean: float, deviation: float) → float`

Возвращает [нормально распределенное](https://en.wikipedia.org/wiki/Normal_distribution), псевдослучайное значение с плавающей точкой из указанного `mean` и стандартного `deviation`. Это также известно как распределение Гаусса.
**Примечание:** Этот метод использует алгоритм [преобразование Box-Muller](https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform).

<a id="entry-2af34799a098cf"></a>

### `randi() → int`

Возвращает случайное беззнаковое 32-битное целое число. Используйте остаток для получения случайного значения в интервале `[0, N - 1]` (где N меньше 2^32).



```gdscript
randi()           #Возвращает случайное целое число от 0 до 2^32 - 1
randi() % 20      # Возвращает случайное целое число от 0 до 19
randi() % 100     # Возвращает случайное целое число от 0 до 99
randi() % 100 + 1 # Возвращает случайное целое число от 1 до 100
```




```csharp
GD.Randi();           // Возвращает случайное целое число от 0 до 2^32 - 1
GD.Randi() % 20;      // Возвращает случайное целое число от 0 до 19
GD.Randi() % 100;     // Возвращает случайное целое число от 0 до 99
GD.Randi() % 100 + 1; // Возвращает случайное целое число от 1 до 100
```

<a id="entry-17b762d81a7e9b"></a>

### `randi_range(from: int, to: int) → int`

Возвращает случайное 32-битное целое число со знаком между `from` и `to` (включительно). Если `to` меньше `from`, они меняются местами.



```gdscript
randi_range(0, 1)      # Возвращает 0 или 1
randi_range(-10, 1000) # Возвращает случайное целое число от -10 до 1000
```




```csharp
GD.RandRange(0, 1);      // Возвращает 0 или 1
GD.RandRange(-10, 1000); // Возвращает случайное целое число от -10 до 1000
```

<a id="entry-5b02ea9bfcc276"></a>

### `randomize() → void`

Рандомизирует начальное число (или внутреннее состояние) генератора случайных чисел. Текущая реализация использует число, основанное на времени устройства.
**Примечание:** Эта функция вызывается автоматически при запуске проекта. Если вам нужно исправить начальное число, чтобы получить последовательные и воспроизводимые результаты, используйте `seed` для инициализации генератора случайных чисел.

<a id="entry-8720d5d106c372"></a>

### `remap(value: float, istart: float, istop: float, ostart: float, ostop: float) → float`

keywords `range, lerp, interpolate`

Отображает `value` из диапазона `[istart, istop]` в `[ostart, ostop]`. См. также `lerp` и `inverse_lerp`. Если `value` находится вне `[istart, istop]`, то результирующее значение также будет вне `[ostart, ostop]`. Если это нежелательно, используйте `clamp` для результата этой функции.


```
remap(75, 0, 100, -1, 1) # Returns 0.5
```


Для сложных случаев использования, когда требуется несколько диапазонов, рассмотрите возможность использования [Curve](type-Curve.md) или [Gradient](type-Gradient.md).
**Примечание:** Если `istart == istop`, возвращаемое значение не определено (скорее всего, NaN, INF или -INF).

<a id="entry-34aa0d6fb1f2c6"></a>

### `rid_allocate_id() → int`

Выделяет уникальный идентификатор, который может использоваться реализацией для построения RID. Это используется в основном из собственных расширений для реализации серверов.

<a id="entry-722362690b7ce1"></a>

### `rid_from_int64(base: int) → RID`

Создает RID из `base`. Используется в основном из собственных расширений для сборки серверов.

<a id="entry-2e0937ac2f56cc"></a>

### `rotate_toward(from: float, to: float, delta: float) → float`

Поворачивает `from` в сторону `to` на величину `delta`. Не пройдет мимо `to`.
Похож на `move_toward`, но интерполирует правильно, когда углы оборачиваются вокруг `@GDScript.TAU`.
Если `delta` отрицательное значение, эта функция будет поворачиваться от `to` к противоположному углу и не будет выходить за пределы противоположного угла.

<a id="entry-606110a22a0c10"></a>

### `round(x: Variant) → Variant`

Округляет `x` до ближайшего целого числа, при этом половинные значения округляются от 0. Поддерживаемые типы: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md).


```
round(2.4) # Возвращает 2
round(2.5) # Возвращает 3
round(2.6) # Возвращает 3
```


См. также `floor`, `ceil` и `snapped`.
**Примечание:** Для лучшей безопасности типов используйте `roundf`, `roundi`, `Vector2.round`, `Vector3.round` или `Vector4.round`.

<a id="entry-a187cf0272c39c"></a>

### `roundf(x: float) → float`

Округляет `x` до ближайшего целого числа, при этом средние значения округляются от 0.
Типо-безопасная версия `round`, возвращающая [float](type-float.md).

<a id="entry-a67bb7b5c88aeb"></a>

### `roundi(x: float) → int`

Округляет `x` до ближайшего целого числа, при этом промежуточные значения округляются от 0.
Безопасная версия для типов `round`, возвращающая [int](type-int.md).

<a id="entry-e91d58c70e32b5"></a>

### `seed(base: int) → void`

Устанавливает начальное значение для генератора случайных чисел в `base`. Установка начального числа вручную может обеспечить согласованные и повторяемые результаты для большинства случайных функций.



```gdscript
var my_seed = "Godot Rocks".hash()
seed(my_seed)
var a = randf() + randi()
seed(my_seed)
var b = randf() + randi()
# a и b теперь идентичны
```




```csharp
ulong mySeed = (ulong)GD.Hash("Godot Rocks");
GD.Seed(mySeed);
var a = GD.Randf() + GD.Randi();
GD.Seed(mySeed);
var b = GD.Randf() + GD.Randi();
// a и b теперь идентичны
```

<a id="entry-5e5698f0f19e74"></a>

### `sign(x: Variant) → Variant`

Возвращает тот же тип [Variant](type-Variant.md), что и `x`, с `-1` для отрицательных значений, `1` для положительных значений и `0` для нулей. Для значений `nan` возвращает 0.
Поддерживаемые типы: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md).


```
sign(-6.0) # Возвращает -1
sign(0.0)  # Возвращает 0
sign(6.0)  # Возвращает 1
sign(NAN)  # Возвращает 0

sign(Vector3(-6.0, 0.0, 6.0)) # Возвращает (-1, 0, 1)
```


**Примечание:** Для лучшей безопасности типов используйте `signf`, `signi`, `Vector2.sign`, `Vector2i.sign`, `Vector3.sign`, `Vector3i.sign`, `Vector4.sign` или `Vector4i.sign`.

<a id="entry-ec39be06b6a55d"></a>

### `signf(x: float) → float`

Возвращает `-1.0`, если `x` отрицательный, `1.0`, если `x` положительный, и `0.0`, если `x` равен нулю. Для `nan` значений `x` он возвращает 0.0.


```
signf(-6.5) # Возвращает -1.0
signf(0.0)  # Возвращает 0.0
signf(6.5)  # Возвращает 1.0
signf(NAN)  # Возвращает 0.0
```

<a id="entry-04a843134cdbb3"></a>

### `signi(x: int) → int`

Возвращает `-1`, если `x` отрицательный, `1`, если `x` положительный, и `0`, если `x` равен нулю.


```
signi(-6) # Возвращает -1
signi(0)  # Возвращает 0
signi(6)  # Возвращает 1
```

<a id="entry-81e39b368ccacf"></a>

### `sin(angle_rad: float) → float`

Возвращает синус угла `angle_rad` в радианах.


```
sin(0.523599)       # Возвращает 0.5
sin(deg_to_rad(90)) # Возвращает 1.0
```

<a id="entry-705b51092235b6"></a>

### `sinh(x: float) → float`

Возвращает гиперболический синус `x`.


```
var a = log(2.0) # Возвращает 0.693147
sinh(a) # Возвращает 0.75
```

<a id="entry-45255584253365"></a>

### `smoothstep(from: float, to: float, x: float) → float`

Возвращает гладкую кубическую интерполяцию Эрмита между `0` и `1`.
Для положительных диапазонов (когда `from <= to`) возвращаемое значение равно `0`, когда `x <= from`, и `1`, когда `x >= to`. Если `x` лежит между `from` и `to`, возвращаемое значение следует S-образной кривой, которая плавно переходит от `0` к `1`.
Для отрицательных диапазонов (когда `from > to`) функция зеркально отражается и возвращает `1`, когда `x <= to` и `0`, когда `x >= from`.
Эта S-образная кривая представляет собой кубический интерполятор Эрмита, заданный как `f(y) = 3*y^2 - 2*y^3`, где `y = (x-from) / (to-from)`.


```
smoothstep(0, 2, -5.0) # Returns 0.0
smoothstep(0, 2, 0.5) # Returns 0.15625
smoothstep(0, 2, 1.0) # Returns 0.5
smoothstep(0, 2, 2.0) # Returns 1.0
```


По сравнению с `ease` со значением кривой `-1.6521`, `smoothstep` возвращает максимально гладкую кривую без резких изменений в производной. Если вам нужно выполнить более сложные переходы, используйте [Tween](type-Tween.md) или [AnimationPlayer](type-AnimationPlayer.md).
[Сравнение возвращаемых значений smoothstep() и ease(x, -1.6521)](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/smoothstep_ease_comparison.png)
[Smoothstep() возвращает значения с положительным, нулевым и отрицательным диапазонами](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/smoothstep_range.webp)

<a id="entry-713421d37a4a39"></a>

### `snapped(x: Variant, step: Variant) → Variant`

Возвращает кратное `step`, которое ближе всего к `x`. Это также можно использовать для округления числа с плавающей точкой до произвольного количества десятичных знаков.
Возвращаемое значение имеет тот же тип [Variant](type-Variant.md), что и `step`. Поддерживаемые типы: [int](type-int.md), [float](type-float.md), [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md), [Vector4i](type-Vector4i.md).


```
snapped(100, 32)  # Returns 96
snapped(3.14159, 0.01)  # Returns 3.14

snapped(Vector2(34, 70), Vector2(8, 8))  # Returns (32, 72)
```


См. также `ceil`, `floor` и `round`.
**Примечание:** Для лучшей безопасности типов используйте `snappedf`, `snappedi`, `Vector2.snapped`, `Vector2i.snapped`, `Vector3.snapped`, `Vector3i.snapped`, `Vector4.snapped`, или `Vector4i.snapped`.

<a id="entry-940eb0ef51f204"></a>

### `snappedf(x: float, step: float) → float`

Возвращает кратное `step`, которое ближе всего к `x`. Это также можно использовать для округления числа с плавающей точкой до произвольного количества десятичных знаков.
Типобезопасная (type-safe) версия `snapped`, возвращающая [float](type-float.md).


```
snappedf(32.0, 2.5)  # Returns 32.5
snappedf(3.14159, 0.01)  # Returns 3.14
```

<a id="entry-b8a5426df96fb4"></a>

### `snappedi(x: float, step: int) → int`

Возвращает кратное `step`, которое ближе всего к `x`.
Типобезопасная версия `snapped`, возвращающая [int](type-int.md).


```
snappedi(53, 16)  # Returns 48
snappedi(4096, 100)  # Returns 4100
```

<a id="entry-f11e2cd2d8ae4f"></a>

### `sqrt(x: float) → float`

Возвращает квадратный корень из `x`, где `x` — неотрицательное число.


```
sqrt(9)     # Returns 3
sqrt(10.24) # Returns 3.2
sqrt(-1)    # Returns NaN
```


**Примечание:** Отрицательные значения `x` возвращают NaN («Not a Number»). В C#, если вам нужны отрицательные входные данные, используйте `System.Numerics.Complex`.

<a id="entry-5a96c92473bc77"></a>

### `step_decimals(x: float) → int`

Возвращает позицию первой ненулевой цифры после десятичной точки. Обратите внимание, что максимальное возвращаемое значение равно 10, что является проектным решением в реализации.


```
var n = step_decimals(5)       # n равен 0
n = step_decimals(1.0005)      # n равен 4
n = step_decimals(0.000000005) # n равен 9
```

<a id="entry-e7e81e54d13159"></a>

### `str() → String`

Модификаторы `vararg`

Преобразует один или несколько аргументов любого типа [Variant](type-Variant.md) в [String](type-String.md) наилучшим возможным способом.


```
var a = [10, 20, 30]
var b = str(a)
print(len(a)) # Выводит 3 (количество элементов в массиве).
print(len(b)) # Выводит 12 (длина строки "[10, 20, 30]").
```

<a id="entry-95317e1fe3943e"></a>

### `str_to_var(string: String) → Variant`

Преобразует отформатированную `string`, возвращенную `var_to_str`, в исходный [Variant](type-Variant.md).



```gdscript
var data = '{ "a": 1, "b": 2 }' # data — это String (строка)
var dict = str_to_var(data)     # dict — это Dictionary (словарь)
print(dict["a"])                # Выводит 1
```




```csharp
string data = "{ \"a\": 1, \"b\": 2 }";           // data — это string
var dict = GD.StrToVar(data).AsGodotDictionary(); // dict — это Dictionary
GD.Print(dict["a"]);                              // Выводит 1
```

<a id="entry-55c3616a292f7f"></a>

### `tan(angle_rad: float) → float`

Возвращает тангенс угла `angle_rad` в радианах.


```
tan(deg_to_rad(45)) # Returns 1
```

<a id="entry-db6036e72061aa"></a>

### `tanh(x: float) → float`

Возвращает гиперболический тангенс `x`.


```
var a = log(2.0) # Returns 0.693147
tanh(a)          # Returns 0.6
```

<a id="entry-93b96c8f66f698"></a>

### `type_convert(variant: Variant, type: int) → Variant`

Преобразует заданный `variant` в заданный `type`, используя значения `Variant.Type`. Этот метод щедро обрабатывает типы: он может автоматически преобразовывать типы массивов, преобразовывать числовые значения [String](type-String.md) в [int](type-int.md) и преобразовывать большинство объектов в [String](type-String.md).
Если преобразование типа невозможно выполнить, этот метод вернет значение по умолчанию для этого типа, например, преобразование [Rect2](type-Rect2.md) в [Vector2](type-Vector2.md) всегда будет возвращать `Vector2.ZERO`. Этот метод никогда не будет отображать сообщения об ошибках, пока `type` является допустимым типом варианта.
Возвращаемое значение — [Variant](type-Variant.md), но данные внутри и их тип будут такими же, как запрошенный тип.


```
type_convert("Hi!", TYPE_INT) # Возвращает 0
type_convert("123", TYPE_INT) # Возвращает 123
type_convert(123.4, TYPE_INT) # Возвращает 123
type_convert(5, TYPE_VECTOR2) # Returns (0, 0)
type_convert("Hi!", TYPE_NIL) # Возвращает null
```

<a id="entry-ddf87910bee0c4"></a>

### `type_string(type: int) → String`

Возвращает понятное человеку имя указанного `type`, используя значения `Variant.Type`.


```
print(TYPE_INT) # Выводит 2
print(type_string(TYPE_INT)) # Выводит "int"
print(type_string(TYPE_STRING)) # Выводит "String"
```


Смотрите также `typeof`.

<a id="entry-e1666bd63bdbbf"></a>

### `typeof(variable: Variant) → int`

Возвращает внутренний тип заданной `variable`, используя значения `Variant.Type`.


```
var json = JSON.new()
json.parse('["a", "b", "c"]')
var result = json.get_data()
if typeof(result) == TYPE_ARRAY:
	print(result[0]) # Выводит "a"
else:
	print("Неожиданный результат!")
```


См. также `type_string`.

<a id="entry-9f31392722b4a2"></a>

### `var_to_bytes(variable: Variant) → PackedByteArray`

Кодирует значение [Variant](type-Variant.md) в массив байтов без кодирования объектов. Десериализацию можно выполнить с помощью `bytes_to_var`.
**Примечание:** Если вам нужна сериализация объектов, см. `var_to_bytes_with_objects`.
**Примечание:** Кодировка [Callable](type-Callable.md) не поддерживается и приведет к пустому значению независимо от данных.

<a id="entry-f4ef84b549714a"></a>

### `var_to_bytes_with_objects(variable: Variant) → PackedByteArray`

Кодирует значение [Variant](type-Variant.md) в массив байтов. Кодирование объектов разрешено (и может потенциально включать исполняемый код). Десериализацию можно выполнить с помощью `bytes_to_var_with_objects`.
**Примечание:** Кодирование [Callable](type-Callable.md) не поддерживается и приведет к пустому значению независимо от данных.

<a id="entry-502173009eab8e"></a>

### `var_to_str(variable: Variant) → String`

Преобразует [Variant](type-Variant.md) `variable` в форматированную [String](type-String.md), которую затем можно проанализировать с помощью `str_to_var`.



```gdscript
var a = { "a": 1, "b": 2 }
print(var_to_str(a))
```




```csharp
var a = new Godot.Collections.Dictionary { ["a"] = 1, ["b"] = 2 };
GD.Print(GD.VarToStr(a));
```



Prints:


```
{
	"a": 1,
	"b": 2
}
```


**Примечание:** Преобразование [Signal](type-Signal.md) или [Callable](type-Callable.md) не поддерживается и приведет к пустому значению для этих типов, независимо от их данных.

<a id="entry-c1b51316fb4471"></a>

### `weakref(obj: Variant) → Variant`

Возвращает экземпляр [WeakRef](type-WeakRef.md), содержащий слабую ссылку на `obj`. Возвращает пустой экземпляр [WeakRef](type-WeakRef.md), если `obj` равен `null`. Выводит ошибку и возвращает `null`, если `obj` не является ни [Object](type-Object.md)-производным, ни `null`.
Слабой ссылки на объект недостаточно, чтобы сохранить объект живым: когда единственные оставшиеся ссылки на референт являются слабыми ссылками, сборка мусора может свободно уничтожить референт и повторно использовать его память для чего-то другого. Однако, пока объект фактически не уничтожен, слабая ссылка может вернуть объект, даже если на него нет сильных ссылок.

<a id="entry-ac795a62804626"></a>

### `wrap(value: Variant, min: Variant, max: Variant) → Variant`

Заключает [Variant](type-Variant.md) `value` между `min` и `max`. `min` — *включительно*, а `max` — *исключительно*. Это можно использовать для создания циклов или бесконечных поверхностей.
Поддерживаются типы вариантов [int](type-int.md) и [float](type-float.md). Если какой-либо из аргументов — [float](type-float.md), функция возвращает [float](type-float.md), в противном случае — [int](type-int.md).


```
var a = wrap(4, 5, 10)
# a это 9 (int)

var a = wrap(7, 5, 10)
# a это 7 (int)

var a = wrap(10.5, 5, 10)
# a это 5.5 (float)
```

<a id="entry-b10326e23399a5"></a>

### `wrapf(value: float, min: float, max: float) → float`

Заключает число с плавающей точкой `value` между `min` и `max`. Значение `min` *включительно*, а значение `max` *исключительно*. Это можно использовать для создания циклов или бесконечных поверхностей.


```
# Бесконечный цикл между 5.0 и 9.9
value = wrapf(value + 0.1, 5.0, 10.0)
```




```
# Бесконечное вращение (в радианах)
angle = wrapf(angle + 0.1, 0.0, TAU)
```




```
# Бесконечное вращение (в радианах)
angle = wrapf(angle + 0.1, -PI, PI)
```


**Примечание:** Если `min` равен `0`, это эквивалентно `fposmod`, поэтому предпочтительнее использовать его. `wrapf` более гибок, чем подход с `fposmod`, поскольку предоставляет пользователю контроль над минимальным значением.

<a id="entry-ab9499f8464b2a"></a>

### `wrapi(value: int, min: int, max: int) → int`

Заключает целое число `value` между `min` и `max`. Значение `min` *включительно*, а значение `max` *исключительно*. Это можно использовать для создания циклов или бесконечных поверхностей.


```
# Бесконечный цикл между 5 и 9
frame = wrapi(frame + 1, 5, 10)
```




```
# result это -2
var result = wrapi(-6, -5, -1)
```

## Свойства

<a id="entry-54c12450562f7e"></a>

### `AccessibilityServer`

Тип `AccessibilityServer`

Синглтон [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-06f4419fe97196"></a>

### `AudioServer`

Тип `AudioServer`

Синглтон [AudioServer](type-AudioServer.md).

<a id="entry-594431176bd0fc"></a>

### `CameraServer`

Тип `CameraServer`

Синглтон [CameraServer](type-CameraServer.md).

<a id="entry-98e1335875e352"></a>

### `ClassDB`

Тип `ClassDB`

Синглтон [ClassDB](type-ClassDB.md).

<a id="entry-82f64cc2313870"></a>

### `DisplayServer`

Тип `DisplayServer`

Синглтон [DisplayServer](type-DisplayServer.md).

<a id="entry-bc8e73935a4727"></a>

### `EditorInterface`

Тип `EditorInterface`

Синглтон [EditorInterface](type-EditorInterface.md).
**Примечание:** Доступно только в сборках редактора.

<a id="entry-48a4a4b80f1284"></a>

### `Engine`

Тип `Engine`

Синглтон [Engine](type-Engine.md).

<a id="entry-d018998f10c4c9"></a>

### `EngineDebugger`

Тип `EngineDebugger`

Синглтон [EngineDebugger](type-EngineDebugger.md).

<a id="entry-b39845d7190c36"></a>

### `GDExtensionManager`

Тип `GDExtensionManager`

Синглтон [GDExtensionManager](type-GDExtensionManager.md).

<a id="entry-280b8faea86f8d"></a>

### `GDScriptLanguageProtocol`

Тип `GDScriptLanguageProtocol`

Синглтон [GDScriptLanguageProtocol](type-GDScriptLanguageProtocol.md).
**Примечание:** Доступен только в сборках редактора.

<a id="entry-33dd10688fb1f9"></a>

### `Geometry2D`

Тип `Geometry2D`

Синглтон [Geometry2D](type-Geometry2D.md).

<a id="entry-b81150fdc07a18"></a>

### `Geometry3D`

Тип `Geometry3D`

Синглтон [Geometry3D](type-Geometry3D.md).

<a id="entry-7e388038206c0f"></a>

### `IP`

Тип `IP`

Синглтон [IP](type-IP.md).

<a id="entry-08a22104aeb3f6"></a>

### `Input`

Тип `Input`

Синглтон [Input](type-Input.md).

<a id="entry-37bc7f063a81a5"></a>

### `InputMap`

Тип `InputMap`

Синглтон [InputMap](type-InputMap.md).

<a id="entry-f60b851f91cc85"></a>

### `JavaClassWrapper`

Тип `JavaClassWrapper`

Синглтон [JavaClassWrapper](type-JavaClassWrapper.md).
**Примечание:** Реализовано только на Android.

<a id="entry-a799c9b8a2254b"></a>

### `JavaScriptBridge`

Тип `JavaScriptBridge`

Синглтон [JavaScriptBridge](type-JavaScriptBridge.md).
**Примечание:** Реализовано только на веб-платформе.

<a id="entry-4234d4318e62ae"></a>

### `Marshalls`

Тип `Marshalls`

Синглтон [Marshalls](type-Marshalls.md).

<a id="entry-9f6552752c9569"></a>

### `NativeMenu`

Тип `NativeMenu`

Синглтон [NativeMenu](type-NativeMenu.md).
**Примечание:** Реализовано только на macOS.

<a id="entry-8f893e61f5d1c5"></a>

### `NavigationMeshGenerator`

Тип `NavigationMeshGenerator`

Синглтон [NavigationMeshGenerator](type-NavigationMeshGenerator.md).

<a id="entry-245da75f86c954"></a>

### `NavigationServer2D`

Тип `NavigationServer2D`

Синглтон [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-57c7befdde7c0b"></a>

### `NavigationServer2DManager`

Тип `NavigationServer2DManager`

Синглтон [NavigationServer2DManager](type-NavigationServer2DManager.md).

<a id="entry-1c6aadab3d6a36"></a>

### `NavigationServer3D`

Тип `NavigationServer3D`

Синглтон [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-88bccd0ae2005a"></a>

### `NavigationServer3DManager`

Тип `NavigationServer3DManager`

Синглтон [NavigationServer3DManager](type-NavigationServer3DManager.md).

<a id="entry-bca335a9d1ad66"></a>

### `OS`

Тип `OS`

Синглтон [OS](type-OS.md).

<a id="entry-7e0bfc4291ec33"></a>

### `Performance`

Тип `Performance`

Синглтон [Performance](type-Performance.md).

<a id="entry-858302957d28da"></a>

### `PhysicsServer2D`

Тип `PhysicsServer2D`

Синглтон [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-510272a2646595"></a>

### `PhysicsServer2DManager`

Тип `PhysicsServer2DManager`

Синглтон [PhysicsServer2DManager](type-PhysicsServer2DManager.md).

<a id="entry-4c8ffc785e6d1e"></a>

### `PhysicsServer3D`

Тип `PhysicsServer3D`

Синглтон [PhysicsServer3D](type-PhysicsServer3D.md).

<a id="entry-8bdabcaad813b2"></a>

### `PhysicsServer3DManager`

Тип `PhysicsServer3DManager`

Синглтон [PhysicsServer3DManager](type-PhysicsServer3DManager.md).

<a id="entry-da23e1373e3358"></a>

### `ProjectSettings`

Тип `ProjectSettings`

Синглтон [ProjectSettings](type-ProjectSettings.md).

<a id="entry-da47c8e4cf976c"></a>

### `RenderingServer`

Тип `RenderingServer`

Синглтон [RenderingServer](type-RenderingServer.md).

<a id="entry-e3d54a0ef50d9c"></a>

### `ResourceLoader`

Тип `ResourceLoader`

Синглтон [ResourceLoader](type-ResourceLoader.md).

<a id="entry-a13e6a64eb9653"></a>

### `ResourceSaver`

Тип `ResourceSaver`

Синглтон [ResourceSaver](type-ResourceSaver.md).

<a id="entry-574206f99c7675"></a>

### `ResourceUID`

Тип `ResourceUID`

Синглтон [ResourceUID](type-ResourceUID.md).

<a id="entry-4b7e48871ebbc2"></a>

### `TextServerManager`

Тип `TextServerManager`

Синглтон [TextServerManager](type-TextServerManager.md).

<a id="entry-bf2eccbc5c0357"></a>

### `ThemeDB`

Тип `ThemeDB`

Синглтон [ThemeDB](type-ThemeDB.md).

<a id="entry-1790c865c2e1b0"></a>

### `Time`

Тип `Time`

Синглтон [Time](type-Time.md).

<a id="entry-207638d2a9db9d"></a>

### `TranslationServer`

Тип `TranslationServer`

Синглтон [TranslationServer](type-TranslationServer.md).

<a id="entry-ba7b784467a03e"></a>

### `WorkerThreadPool`

Тип `WorkerThreadPool`

Синглтон [WorkerThreadPool](type-WorkerThreadPool.md).

<a id="entry-a4fc0d89483bf1"></a>

### `XRServer`

Тип `XRServer`

Синглтон [XRServer](type-XRServer.md).

## Константы и перечисления

<a id="entry-36e36286faadda"></a>

### `SIDE_LEFT`

Значение `0` · Перечисление `Side`

Левая сторона, обычно используется для классов, производных от [Control](type-Control.md) или [StyleBox](type-StyleBox.md).

<a id="entry-de4a0a46897efb"></a>

### `SIDE_TOP`

Значение `1` · Перечисление `Side`

Верхняя сторона, обычно используется для классов, производных от [Control](type-Control.md) или [StyleBox](type-StyleBox.md).

<a id="entry-9e25922f0f3f72"></a>

### `SIDE_RIGHT`

Значение `2` · Перечисление `Side`

Правая сторона, обычно используется для классов, производных от [Control](type-Control.md) или [StyleBox](type-StyleBox.md).

<a id="entry-eb9b18ae6ca351"></a>

### `SIDE_BOTTOM`

Значение `3` · Перечисление `Side`

Нижняя сторона, обычно используется для классов, производных от [Control](type-Control.md) или [StyleBox](type-StyleBox.md).

<a id="entry-4c151e47289b0c"></a>

### `CORNER_TOP_LEFT`

Значение `0` · Перечисление `Corner`

Верхний левый угол.

<a id="entry-51653b0c8c8a6a"></a>

### `CORNER_TOP_RIGHT`

Значение `1` · Перечисление `Corner`

Верхний правый угол.

<a id="entry-4f74ffafa923ee"></a>

### `CORNER_BOTTOM_RIGHT`

Значение `2` · Перечисление `Corner`

Нижний правый угол.

<a id="entry-ff41547a8e37c7"></a>

### `CORNER_BOTTOM_LEFT`

Значение `3` · Перечисление `Corner`

Нижний левый угол.

<a id="entry-b60bd483e0cc0f"></a>

### `VERTICAL`

Значение `1` · Перечисление `Orientation`

Общее вертикальное выравнивание, обычно используется для [Separator](type-Separator.md), [ScrollBar](type-ScrollBar.md), [Slider](type-Slider.md) и т.д.

<a id="entry-d108574c369c0c"></a>

### `HORIZONTAL`

Значение `0` · Перечисление `Orientation`

Общее горизонтальное выравнивание, обычно используется для [Separator](type-Separator.md), [ScrollBar](type-ScrollBar.md), [Slider](type-Slider.md) и т.д.

<a id="entry-60097943c19136"></a>

### `CLOCKWISE`

Значение `0` · Перечисление `ClockDirection`

Вращение по часовой стрелке. Используется некоторыми методами (например `Image.rotate_90`).

<a id="entry-9d46a0960096d7"></a>

### `COUNTERCLOCKWISE`

Значение `1` · Перечисление `ClockDirection`

Вращение против часовой стрелки. Используется некоторыми методами (например, `Image.rotate_90`).

<a id="entry-cd12b849f1e5ab"></a>

### `HORIZONTAL_ALIGNMENT_LEFT`

Значение `0` · Перечисление `HorizontalAlignment`

Горизонтальное выравнивание по левому краю, обычно для классов, содержащих текст.

<a id="entry-b56ac71f7e9f2d"></a>

### `HORIZONTAL_ALIGNMENT_CENTER`

Значение `1` · Перечисление `HorizontalAlignment`

Горизонтальное выравнивание по центру, обычно для классов, содержащих текст.

<a id="entry-43e423556f86f4"></a>

### `HORIZONTAL_ALIGNMENT_RIGHT`

Значение `2` · Перечисление `HorizontalAlignment`

Горизонтальное выравнивание по правому краю, обычно для классов, содержащих текст.

<a id="entry-a35e425e223c54"></a>

### `HORIZONTAL_ALIGNMENT_FILL`

Значение `3` · Перечисление `HorizontalAlignment`

Расширить строку по ширине, обычно для текстовых классов.

<a id="entry-3d96ed8d24981c"></a>

### `VERTICAL_ALIGNMENT_TOP`

Значение `0` · Перечисление `VerticalAlignment`

Вертикальное выравнивание сверху, обычно для классов, содержащих текст.

<a id="entry-d69502177af5c0"></a>

### `VERTICAL_ALIGNMENT_CENTER`

Значение `1` · Перечисление `VerticalAlignment`

Вертикальное выравнивание по центру, обычно для классов, содержащих текст.

<a id="entry-6260a71bc83318"></a>

### `VERTICAL_ALIGNMENT_BOTTOM`

Значение `2` · Перечисление `VerticalAlignment`

Вертикальное выравнивание снизу, обычно для классов, содержащих текст.

<a id="entry-3ad2f9ad084b07"></a>

### `VERTICAL_ALIGNMENT_FILL`

Значение `3` · Перечисление `VerticalAlignment`

Расширить строки по высоте, обычно для текстовых классов.

<a id="entry-e894aeca1c244d"></a>

### `INLINE_ALIGNMENT_TOP_TO`

Значение `0` · Перечисление `InlineAlignment`

Выравнивает верх встроенного объекта (например, изображения, таблицы) к позиции текста, определённой константой `INLINE_ALIGNMENT_TO_*`.

<a id="entry-21891b930757b0"></a>

### `INLINE_ALIGNMENT_CENTER_TO`

Значение `1` · Перечисление `InlineAlignment`

Выравнивает центр встроенного объекта (например, изображения, таблицы) к позиции текста, определённой константой `INLINE_ALIGNMENT_TO_*`.

<a id="entry-3d779918792465"></a>

### `INLINE_ALIGNMENT_BASELINE_TO`

Значение `3` · Перечисление `InlineAlignment`

Выравнивает базовую линию (определенную пользователем) встроенного объекта (например, изображение, таблица), относительно положения текста, указанного константой `INLINE_ALIGNMENT_TO_*` .

<a id="entry-1ec28e95ed698d"></a>

### `INLINE_ALIGNMENT_BOTTOM_TO`

Значение `2` · Перечисление `InlineAlignment`

Выравнивает низ встроенного объекта (например, изображения, таблицы) к позиции текста, определённой константой `INLINE_ALIGNMENT_TO_*`.

<a id="entry-eda2b86eb486cc"></a>

### `INLINE_ALIGNMENT_TO_TOP`

Значение `0` · Перечисление `InlineAlignment`

Выравнивает позицию встроенного объекта (например, изображения, таблицы), определённой константой `INLINE_ALIGNMENT_*_TO` к верху текста.

<a id="entry-4a41d406bac837"></a>

### `INLINE_ALIGNMENT_TO_CENTER`

Значение `4` · Перечисление `InlineAlignment`

Выравнивает позицию встроенного объекта (например, изображения, таблицы), определённой константой `INLINE_ALIGNMENT_*_TO` к центру текста.

<a id="entry-de80e3c84bc658"></a>

### `INLINE_ALIGNMENT_TO_BASELINE`

Значение `8` · Перечисление `InlineAlignment`

Выравнивает положение встроенного объекта (например, изображение, таблица) указанного константой `INLINE_ALIGNMENT_*_TO`, относительно базовой линии текста.

<a id="entry-8c238d8d6e79ff"></a>

### `INLINE_ALIGNMENT_TO_BOTTOM`

Значение `12` · Перечисление `InlineAlignment`

Выравнивает встроенный объект (например, изображение, таблица) по нижней части текста.

<a id="entry-6ea5c0c4175033"></a>

### `INLINE_ALIGNMENT_TOP`

Значение `0` · Перечисление `InlineAlignment`

Выравнивает верхнюю часть встроенного объекта (например, изображение, таблица) относительно верхней части текста. Аналогично `INLINE_ALIGNMENT_TOP_TO | INLINE_ALIGNMENT_TO_TOP`.

<a id="entry-7c298860d13c40"></a>

### `INLINE_ALIGNMENT_CENTER`

Значение `5` · Перечисление `InlineAlignment`

Выравнивает центр встроенного объекта (например, изображение, таблица) по центру текста. Аналогично `INLINE_ALIGNMENT_CENTER_TO | INLINE_ALIGNMENT_TO_CENTER`.

<a id="entry-468a949652aaf8"></a>

### `INLINE_ALIGNMENT_BOTTOM`

Значение `14` · Перечисление `InlineAlignment`

Выравнивает нижнюю часть встроенного объекта (например, изображение, таблица) по нижней части текста. Аналогично `INLINE_ALIGNMENT_BOTTOM_TO | INLINE_ALIGNMENT_TO_BOTTOM`.

<a id="entry-2644f7343a11a6"></a>

### `INLINE_ALIGNMENT_IMAGE_MASK`

Значение `3` · Перечисление `InlineAlignment`

Битовая маска для констант выравнивания `INLINE_ALIGNMENT_*_TO`.

<a id="entry-e9b80a1cc03ff5"></a>

### `INLINE_ALIGNMENT_TEXT_MASK`

Значение `12` · Перечисление `InlineAlignment`

Битовая маска для констант выравнивания `INLINE_ALIGNMENT_*_TO`.

<a id="entry-ace06538187169"></a>

### `EULER_ORDER_XYZ`

Значение `0` · Перечисление `EulerOrder`

Указывает, что углы Эйлера должны располагаться в заданном порядке XYZ. При композиции вращения происходят вокруг локальных осей X, Y и Z в указанном порядке. При декомпозиции порядок меняется на обратный: сначала Z, затем Y, а X последним.

<a id="entry-89a290ab681c83"></a>

### `EULER_ORDER_XZY`

Значение `1` · Перечисление `EulerOrder`

Указывает, что углы Эйлера должны располагаться в исходном порядке XZY. При композиции вращения происходят вокруг локальных осей X, Z и Y в указанном порядке. При декомпозиции порядок меняется на обратный: сначала Y, затем Z, и последним X.

<a id="entry-28c2639abd6617"></a>

### `EULER_ORDER_YXZ`

Значение `2` · Перечисление `EulerOrder`

Указывает, что углы Эйлера должны быть расположены в исходном порядке YXZ. При композиции вращения происходят вокруг локальных осей Y, X и Z в указанном порядке. При декомпозиции порядок меняется на обратный: сначала Z, затем X, и последним Y.

<a id="entry-740a24d9f351ce"></a>

### `EULER_ORDER_YZX`

Значение `3` · Перечисление `EulerOrder`

Указывает, что углы Эйлера должны быть расположены в исходном порядке YZX. При композиции вращения происходят вокруг локальных осей Y, Z и X в указанном порядке. При декомпозиции порядок меняется на обратный: сначала X, затем Z, и последним Y.

<a id="entry-74c97282b80f4f"></a>

### `EULER_ORDER_ZXY`

Значение `4` · Перечисление `EulerOrder`

Указывает, что углы Эйлера должны располагаться в исходном порядке ZXY. При композиции вращения происходят вокруг локальных осей Z, X и Y в указанном порядке. При декомпозиции порядок меняется на обратный: сначала Y, затем X, а Z последним.

<a id="entry-95a2db064bc96f"></a>

### `EULER_ORDER_ZYX`

Значение `5` · Перечисление `EulerOrder`

Указывает, что углы Эйлера должны располагаться в порядке, заданном координатами ZYX. При композиции вращения происходят вокруг локальных осей Z, Y и X в указанном порядке. При декомпозиции порядок меняется на обратный: сначала X, затем Y, а Z последним.

<a id="entry-67dc97478f3e20"></a>

### `KEY_NONE`

Значение `0` · Перечисление `Key`

Значение перечисления, которые не соответствует ни одному ключу. Это используется для инициализации свойств `Key` с общим состоянием.

<a id="entry-9ff2b39002c3cf"></a>

### `KEY_SPECIAL`

Значение `4194304` · Перечисление `Key`

Коды клавиш с этим битом не подлежат печати.

<a id="entry-d02cb3d817dbce"></a>

### `KEY_ESCAPE`

Значение `4194305` · Перечисление `Key`

Клавиша Escape.

<a id="entry-310eac8d6c2cf1"></a>

### `KEY_TAB`

Значение `4194306` · Перечисление `Key`

Клавиша Tab.

<a id="entry-8d7e7d278debda"></a>

### `KEY_BACKTAB`

Значение `4194307` · Перечисление `Key`

Клавиша Shift + Tab.

<a id="entry-55e8269eeb8759"></a>

### `KEY_BACKSPACE`

Значение `4194308` · Перечисление `Key`

Клавиша Backspace.

<a id="entry-8659b76ed30401"></a>

### `KEY_ENTER`

Значение `4194309` · Перечисление `Key`

Клавиша возврата (на основной клавиатуре).

<a id="entry-99a17ea10cd4c2"></a>

### `KEY_KP_ENTER`

Значение `4194310` · Перечисление `Key`

Клавиша ввода на цифровой клавиатуре.

<a id="entry-eb98a52125232c"></a>

### `KEY_INSERT`

Значение `4194311` · Перечисление `Key`

Клавиша Insert.

<a id="entry-dc3e372f403c01"></a>

### `KEY_DELETE`

Значение `4194312` · Перечисление `Key`

Клавиша Delete.

<a id="entry-df138a06cd4b71"></a>

### `KEY_PAUSE`

Значение `4194313` · Перечисление `Key`

Клавиша Pause.

<a id="entry-4f639b6ebfd372"></a>

### `KEY_PRINT`

Значение `4194314` · Перечисление `Key`

Клавиша Print Screen.

<a id="entry-9a78c4166e7ce4"></a>

### `KEY_SYSREQ`

Значение `4194315` · Перечисление `Key`

Клавиша System Request.

<a id="entry-788fda5e359829"></a>

### `KEY_CLEAR`

Значение `4194316` · Перечисление `Key`

Клавиша очистки.

<a id="entry-3c8cc894af4172"></a>

### `KEY_HOME`

Значение `4194317` · Перечисление `Key`

Клавиша Home.

<a id="entry-82e4aee787236c"></a>

### `KEY_END`

Значение `4194318` · Перечисление `Key`

Клавиша End.

<a id="entry-5fb1d5e10daf2f"></a>

### `KEY_LEFT`

Значение `4194319` · Перечисление `Key`

Клавиша со стрелкой влево.

<a id="entry-c97a05f2c940a1"></a>

### `KEY_UP`

Значение `4194320` · Перечисление `Key`

Клавиша со стрелкой вверх.

<a id="entry-01739b0a90e943"></a>

### `KEY_RIGHT`

Значение `4194321` · Перечисление `Key`

Клавиша со стрелкой вправо.

<a id="entry-3ad478615066bc"></a>

### `KEY_DOWN`

Значение `4194322` · Перечисление `Key`

Клавиша со стрелкой вниз.

<a id="entry-75b3b726fbfa89"></a>

### `KEY_PAGEUP`

Значение `4194323` · Перечисление `Key`

Клавиша Page Up.

<a id="entry-846c8880e18b13"></a>

### `KEY_PAGEDOWN`

Значение `4194324` · Перечисление `Key`

Клавиша Page Down.

<a id="entry-46c0e626bb4c83"></a>

### `KEY_SHIFT`

Значение `4194325` · Перечисление `Key`

Клавиша Shift.

<a id="entry-13d6288efb0b99"></a>

### `KEY_CTRL`

Значение `4194326` · Перечисление `Key`

Клавиша Control.

<a id="entry-b7312ae7c77fc3"></a>

### `KEY_META`

Значение `4194327` · Перечисление `Key`

Клавиша Meta.

<a id="entry-607fec20b9dbe3"></a>

### `KEY_ALT`

Значение `4194328` · Перечисление `Key`

Клавиша Alt.

<a id="entry-d6f507b0a57daf"></a>

### `KEY_CAPSLOCK`

Значение `4194329` · Перечисление `Key`

Клавиша Caps Lock.

<a id="entry-b7cabc805da82e"></a>

### `KEY_NUMLOCK`

Значение `4194330` · Перечисление `Key`

Клавиша Num Lock.

<a id="entry-37c5dd5f991bdf"></a>

### `KEY_SCROLLLOCK`

Значение `4194331` · Перечисление `Key`

Клавиша Scroll Lock.

<a id="entry-adb88db1d7e018"></a>

### `KEY_F1`

Значение `4194332` · Перечисление `Key`

Клавиша F1.

<a id="entry-ee97258ef83766"></a>

### `KEY_F2`

Значение `4194333` · Перечисление `Key`

Клавиша F2.

<a id="entry-1801e7e313740d"></a>

### `KEY_F3`

Значение `4194334` · Перечисление `Key`

Клавиша F3.

<a id="entry-dbd41c7b9e3751"></a>

### `KEY_F4`

Значение `4194335` · Перечисление `Key`

Клавиша F4.

<a id="entry-3ec27066fa7e4d"></a>

### `KEY_F5`

Значение `4194336` · Перечисление `Key`

Клавиша F5.

<a id="entry-b703277dfef83e"></a>

### `KEY_F6`

Значение `4194337` · Перечисление `Key`

Клавиша F6.

<a id="entry-6c3e22bfefe54d"></a>

### `KEY_F7`

Значение `4194338` · Перечисление `Key`

Клавиша F7.

<a id="entry-4b09be854c7afa"></a>

### `KEY_F8`

Значение `4194339` · Перечисление `Key`

Клавиша F8.

<a id="entry-023e19adbbd8c2"></a>

### `KEY_F9`

Значение `4194340` · Перечисление `Key`

Клавиша F9.

<a id="entry-107a68343b89e5"></a>

### `KEY_F10`

Значение `4194341` · Перечисление `Key`

Клавиша F10.

<a id="entry-332bec27d398bc"></a>

### `KEY_F11`

Значение `4194342` · Перечисление `Key`

Клавиша F11.

<a id="entry-70f0aa9634c66c"></a>

### `KEY_F12`

Значение `4194343` · Перечисление `Key`

Клавиша F12.

<a id="entry-5db1811e1f128b"></a>

### `KEY_F13`

Значение `4194344` · Перечисление `Key`

Клавиша F13.

<a id="entry-c1bdeb8f7895ef"></a>

### `KEY_F14`

Значение `4194345` · Перечисление `Key`

Клавиша F14.

<a id="entry-a13720e9e7660a"></a>

### `KEY_F15`

Значение `4194346` · Перечисление `Key`

Клавиша F15.

<a id="entry-948239090e4dbe"></a>

### `KEY_F16`

Значение `4194347` · Перечисление `Key`

Клавиша F16.

<a id="entry-b058198196b2eb"></a>

### `KEY_F17`

Значение `4194348` · Перечисление `Key`

Клавиша F17.

<a id="entry-dfa767fd32c2b3"></a>

### `KEY_F18`

Значение `4194349` · Перечисление `Key`

Клавиша F18.

<a id="entry-6649dc4d724638"></a>

### `KEY_F19`

Значение `4194350` · Перечисление `Key`

Клавиша F19.

<a id="entry-c16a5e87bcb4f5"></a>

### `KEY_F20`

Значение `4194351` · Перечисление `Key`

Клавиша F20.

<a id="entry-3f7ce307ffeaa8"></a>

### `KEY_F21`

Значение `4194352` · Перечисление `Key`

Клавиша F21.

<a id="entry-a24fb6e7a74f7f"></a>

### `KEY_F22`

Значение `4194353` · Перечисление `Key`

Клавиша F22.

<a id="entry-9bfc35e4f3e0bc"></a>

### `KEY_F23`

Значение `4194354` · Перечисление `Key`

Клавиша F23.

<a id="entry-d5ac7b1186b39e"></a>

### `KEY_F24`

Значение `4194355` · Перечисление `Key`

Клавиша F24.

<a id="entry-ec3918b59d3316"></a>

### `KEY_F25`

Значение `4194356` · Перечисление `Key`

Клавиша F25. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-af61decf0d13df"></a>

### `KEY_F26`

Значение `4194357` · Перечисление `Key`

Клавиша F26. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-22c3357bd67c4c"></a>

### `KEY_F27`

Значение `4194358` · Перечисление `Key`

Клавиша F27. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-2afad99ca54e3c"></a>

### `KEY_F28`

Значение `4194359` · Перечисление `Key`

Клавиша F28. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-ebe1e9adc3292d"></a>

### `KEY_F29`

Значение `4194360` · Перечисление `Key`

Клавиша F29. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-dbac92b2191d59"></a>

### `KEY_F30`

Значение `4194361` · Перечисление `Key`

Клавиша F30. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-3bdefef2f74594"></a>

### `KEY_F31`

Значение `4194362` · Перечисление `Key`

Клавиша F31. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-af78938a8063a6"></a>

### `KEY_F32`

Значение `4194363` · Перечисление `Key`

Клавиша F32. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-faa82fe25c63f5"></a>

### `KEY_F33`

Значение `4194364` · Перечисление `Key`

Клавиша F33. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-9a96121839a861"></a>

### `KEY_F34`

Значение `4194365` · Перечисление `Key`

Клавиша F34. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-fb85d0035d2f56"></a>

### `KEY_F35`

Значение `4194366` · Перечисление `Key`

Клавиша F35. Поддерживается только в macOS и Linux, из-за ограничений Windows.

<a id="entry-a78a790e05cba4"></a>

### `KEY_KP_MULTIPLY`

Значение `4194433` · Перечисление `Key`

Клавиша умножения (*) на цифровой клавиатуре.

<a id="entry-7f11eb40d21aa4"></a>

### `KEY_KP_DIVIDE`

Значение `4194434` · Перечисление `Key`

Клавиша деления (/) на цифровой клавиатуре.

<a id="entry-657f5e4f0c1703"></a>

### `KEY_KP_SUBTRACT`

Значение `4194435` · Перечисление `Key`

Клавиша вычитания (-) на цифровой клавиатуре.

<a id="entry-5ba7b55950e47d"></a>

### `KEY_KP_PERIOD`

Значение `4194436` · Перечисление `Key`

Клавиша точки (.) на цифровой клавиатуре.

<a id="entry-fa94ac93f354a3"></a>

### `KEY_KP_ADD`

Значение `4194437` · Перечисление `Key`

Клавиша сложения (+) на цифровой клавиатуре.

<a id="entry-d3a77aff9f6cfd"></a>

### `KEY_KP_0`

Значение `4194438` · Перечисление `Key`

Цифра 0 на цифровой клавиатуре.

<a id="entry-1e66758f59b887"></a>

### `KEY_KP_1`

Значение `4194439` · Перечисление `Key`

Цифра 1 на цифровой клавиатуре.

<a id="entry-668eebe69cf048"></a>

### `KEY_KP_2`

Значение `4194440` · Перечисление `Key`

Цифра 2 на цифровой клавиатуре.

<a id="entry-5006263b3abb10"></a>

### `KEY_KP_3`

Значение `4194441` · Перечисление `Key`

Цифра 3 на цифровой клавиатуре.

<a id="entry-8961ffe7c07332"></a>

### `KEY_KP_4`

Значение `4194442` · Перечисление `Key`

Цифра 4 на цифровой клавиатуре.

<a id="entry-e623dbdfd755d8"></a>

### `KEY_KP_5`

Значение `4194443` · Перечисление `Key`

Цифра 5 на цифровой клавиатуре.

<a id="entry-2dd31c441d3774"></a>

### `KEY_KP_6`

Значение `4194444` · Перечисление `Key`

Цифра 6 на цифровой клавиатуре.

<a id="entry-db3163c0d865c5"></a>

### `KEY_KP_7`

Значение `4194445` · Перечисление `Key`

Цифра 7 на цифровой клавиатуре.

<a id="entry-cc9ea7041d23ac"></a>

### `KEY_KP_8`

Значение `4194446` · Перечисление `Key`

Цифра 8 на цифровой клавиатуре.

<a id="entry-1afab90d5c7ae0"></a>

### `KEY_KP_9`

Значение `4194447` · Перечисление `Key`

Цифра 9 на цифровой клавиатуре.

<a id="entry-5283d7a0b45e6d"></a>

### `KEY_MENU`

Значение `4194370` · Перечисление `Key`

Клавиша контекстного меню.

<a id="entry-111aa1d04c7eac"></a>

### `KEY_HYPER`

Значение `4194371` · Перечисление `Key`

Гипер ключ. (Только в Linux/X11).

<a id="entry-d89385e54f386e"></a>

### `KEY_HELP`

Значение `4194373` · Перечисление `Key`

Клавиша помощи.

<a id="entry-820d1d4d042042"></a>

### `KEY_BACK`

Значение `4194376` · Перечисление `Key`

Клавиша «Назад».

<a id="entry-40e79a8946f968"></a>

### `KEY_FORWARD`

Значение `4194377` · Перечисление `Key`

Клавиша «Вперед».

<a id="entry-9e0d991b8be70d"></a>

### `KEY_STOP`

Значение `4194378` · Перечисление `Key`

Клавиша остановки мультимедиа.

<a id="entry-bf0f4d661c8fad"></a>

### `KEY_REFRESH`

Значение `4194379` · Перечисление `Key`

Клавиша «Обновить».

<a id="entry-8ec00efe205d4c"></a>

### `KEY_VOLUMEDOWN`

Значение `4194380` · Перечисление `Key`

Клавиша уменьшения громкости.

<a id="entry-ca7ced33e3f306"></a>

### `KEY_VOLUMEMUTE`

Значение `4194381` · Перечисление `Key`

Клавиша отключения звука.

<a id="entry-2c1524a302a44d"></a>

### `KEY_VOLUMEUP`

Значение `4194382` · Перечисление `Key`

Клавиша увеличения громкости.

<a id="entry-c7a06763da472e"></a>

### `KEY_MEDIAPLAY`

Значение `4194388` · Перечисление `Key`

Клавиша воспроизведения мультимедиа.

<a id="entry-d34d2e2131fecd"></a>

### `KEY_MEDIASTOP`

Значение `4194389` · Перечисление `Key`

Клавиша остановки мультимедиа.

<a id="entry-6c2e467d25ca32"></a>

### `KEY_MEDIAPREVIOUS`

Значение `4194390` · Перечисление `Key`

Клавиша «Предыдущая песня».

<a id="entry-451b25920feef3"></a>

### `KEY_MEDIANEXT`

Значение `4194391` · Перечисление `Key`

Клавиша «Следующая песня».

<a id="entry-0d04a33b10b59b"></a>

### `KEY_MEDIARECORD`

Значение `4194392` · Перечисление `Key`

Клавиша «Медиа-запись».

<a id="entry-8984e113929fea"></a>

### `KEY_HOMEPAGE`

Значение `4194393` · Перечисление `Key`

Клавиша «Домашняя страница».

<a id="entry-99b0816597cf5e"></a>

### `KEY_FAVORITES`

Значение `4194394` · Перечисление `Key`

Клавиша "Избранное".

<a id="entry-dc530a9c24977e"></a>

### `KEY_SEARCH`

Значение `4194395` · Перечисление `Key`

Клавиша поиска.

<a id="entry-af1d1bc3eece0c"></a>

### `KEY_STANDBY`

Значение `4194396` · Перечисление `Key`

Клавиша выключения.

<a id="entry-2455d1ddddfca6"></a>

### `KEY_OPENURL`

Значение `4194397` · Перечисление `Key`

Клавиша «Открыть URL / Запустить браузер».

<a id="entry-bd22df5717a22e"></a>

### `KEY_LAUNCHMAIL`

Значение `4194398` · Перечисление `Key`

Клавиша «Запустить почту».

<a id="entry-60a37395c997c3"></a>

### `KEY_LAUNCHMEDIA`

Значение `4194399` · Перечисление `Key`

Клавиша «Запуск Медиа».

<a id="entry-14140913e72616"></a>

### `KEY_LAUNCH0`

Значение `4194400` · Перечисление `Key`

Клавиша запуска 0.

<a id="entry-68dfd3593aa282"></a>

### `KEY_LAUNCH1`

Значение `4194401` · Перечисление `Key`

Клавиша запуска 1.

<a id="entry-e3c2e6a01ac429"></a>

### `KEY_LAUNCH2`

Значение `4194402` · Перечисление `Key`

Клавиша запуска 2.

<a id="entry-b90a2ba3dc776a"></a>

### `KEY_LAUNCH3`

Значение `4194403` · Перечисление `Key`

Клавиша запуска 3.

<a id="entry-5641ca7003f078"></a>

### `KEY_LAUNCH4`

Значение `4194404` · Перечисление `Key`

Клавиша запуска 4.

<a id="entry-90d46e284766f8"></a>

### `KEY_LAUNCH5`

Значение `4194405` · Перечисление `Key`

Клавиша запуска 5.

<a id="entry-05e4dad457cf14"></a>

### `KEY_LAUNCH6`

Значение `4194406` · Перечисление `Key`

Клавиша запуска 6.

<a id="entry-27b0831ae88fc2"></a>

### `KEY_LAUNCH7`

Значение `4194407` · Перечисление `Key`

Клавиша запуска 7.

<a id="entry-a43be22b539364"></a>

### `KEY_LAUNCH8`

Значение `4194408` · Перечисление `Key`

Клавиша запуска 8.

<a id="entry-c9421141e6d130"></a>

### `KEY_LAUNCH9`

Значение `4194409` · Перечисление `Key`

Клавиша запуска 9.

<a id="entry-b0d4292b4cab2a"></a>

### `KEY_LAUNCHA`

Значение `4194410` · Перечисление `Key`

Клавиша запуска A.

<a id="entry-532776e1df9694"></a>

### `KEY_LAUNCHB`

Значение `4194411` · Перечисление `Key`

Клавиша запуска B.

<a id="entry-4c9ac8ad3eb1e5"></a>

### `KEY_LAUNCHC`

Значение `4194412` · Перечисление `Key`

Клавиша запуска C.

<a id="entry-6b8c26bf589af3"></a>

### `KEY_LAUNCHD`

Значение `4194413` · Перечисление `Key`

Клавиша запуска D.

<a id="entry-09f46dc6c80312"></a>

### `KEY_LAUNCHE`

Значение `4194414` · Перечисление `Key`

Клавиша запуска E.

<a id="entry-3a5fc4f65bb90a"></a>

### `KEY_LAUNCHF`

Значение `4194415` · Перечисление `Key`

Клавиша запуска F.

<a id="entry-f528654440ed1f"></a>

### `KEY_GLOBE`

Значение `4194416` · Перечисление `Key`

Клавиша «Глобус» на клавиатуре Mac/iPad.

<a id="entry-fb3bd0b4372716"></a>

### `KEY_KEYBOARD`

Значение `4194417` · Перечисление `Key`

Клавиша «Экранная клавиатура» на клавиатуре iPad.

<a id="entry-e30d0e7f2c4aca"></a>

### `KEY_JIS_EISU`

Значение `4194418` · Перечисление `Key`

Клавиша 英数 (Буквенно-цифровая) на клавиатуре Mac.

<a id="entry-b9ba53490805f3"></a>

### `KEY_JIS_KANA`

Значение `4194419` · Перечисление `Key`

Клавиша かな (Кана) на клавиатуре Mac.

<a id="entry-42f9f451ba4430"></a>

### `KEY_UNKNOWN`

Значение `8388607` · Перечисление `Key`

Неизвестная клавиша.

<a id="entry-7548c911eeac66"></a>

### `KEY_SPACE`

Значение `32` · Перечисление `Key`

Клавиша пробела.

<a id="entry-a9c78482c9e614"></a>

### `KEY_EXCLAM`

Значение `33` · Перечисление `Key`

Клавиша восклицательного знака (`!`).

<a id="entry-515ab7992c63a7"></a>

### `KEY_QUOTEDBL`

Значение `34` · Перечисление `Key`

Двойная кавычка (`"`).

<a id="entry-2d13590afbc05f"></a>

### `KEY_NUMBERSIGN`

Значение `35` · Перечисление `Key` · keywords `pound, hash`

Знак числа или клавиша *решетки* (`#`).

<a id="entry-43ba9ddc6ec741"></a>

### `KEY_DOLLAR`

Значение `36` · Перечисление `Key`

Клавиша со знаком доллара (`$`).

<a id="entry-576f2811a4797c"></a>

### `KEY_PERCENT`

Значение `37` · Перечисление `Key`

Клавиша знака процента (`%`).

<a id="entry-9fb84d50e2141c"></a>

### `KEY_AMPERSAND`

Значение `38` · Перечисление `Key`

Клавиша амперсанда (`&`).

<a id="entry-e8c64b83eacdac"></a>

### `KEY_APOSTROPHE`

Значение `39` · Перечисление `Key`

Клавиша апострофа (`'`).

<a id="entry-d2214498b5a43f"></a>

### `KEY_PARENLEFT`

Значение `40` · Перечисление `Key` · keywords `open round bracket`

Клавиша левой скобки (`(`).

<a id="entry-70a5929226be36"></a>

### `KEY_PARENRIGHT`

Значение `41` · Перечисление `Key` · keywords `close round bracket`

Клавиша правой скобки (`(`).

<a id="entry-1dc7688e0e03c8"></a>

### `KEY_ASTERISK`

Значение `42` · Перечисление `Key`

Клавиша звездочки (знак сноски, умножения) (`*`).

<a id="entry-34f8f3011c8156"></a>

### `KEY_PLUS`

Значение `43` · Перечисление `Key`

Клавиша плюс (`+`).

<a id="entry-7bc68582d25437"></a>

### `KEY_COMMA`

Значение `44` · Перечисление `Key`

Клавиша запятая (`,`).

<a id="entry-3992ac077f354c"></a>

### `KEY_MINUS`

Значение `45` · Перечисление `Key` · keywords `hyphen`

Клавиша минус (`-`).

<a id="entry-f641afc3225601"></a>

### `KEY_PERIOD`

Значение `46` · Перечисление `Key` · keywords `dot`

Клавиша точки (`.`).

<a id="entry-6182bf8b5f281a"></a>

### `KEY_SLASH`

Значение `47` · Перечисление `Key`

Клавиша слэш (деления) (`/`).

<a id="entry-196ca82cf99519"></a>

### `KEY_0`

Значение `48` · Перечисление `Key`

Клавиша 0.

<a id="entry-ef14aef157ab5d"></a>

### `KEY_1`

Значение `49` · Перечисление `Key`

Клавиша 1.

<a id="entry-31564a4a0bcc08"></a>

### `KEY_2`

Значение `50` · Перечисление `Key`

Клавиша 2.

<a id="entry-2705d4156cd98f"></a>

### `KEY_3`

Значение `51` · Перечисление `Key`

Клавиша 3.

<a id="entry-b528d6bd141c93"></a>

### `KEY_4`

Значение `52` · Перечисление `Key`

Клавиша 4.

<a id="entry-c388f673e07865"></a>

### `KEY_5`

Значение `53` · Перечисление `Key`

Клавиша 5.

<a id="entry-5b4dc95a8dc6d7"></a>

### `KEY_6`

Значение `54` · Перечисление `Key`

Клавиша 6.

<a id="entry-6602407ea31e62"></a>

### `KEY_7`

Значение `55` · Перечисление `Key`

Клавиша 7.

<a id="entry-6584e8ead81b93"></a>

### `KEY_8`

Значение `56` · Перечисление `Key`

Клавиша 8.

<a id="entry-0ce1698fdb6231"></a>

### `KEY_9`

Значение `57` · Перечисление `Key`

Клавиша 9.

<a id="entry-9eceb6f09cf9d9"></a>

### `KEY_COLON`

Значение `58` · Перечисление `Key`

Клавиша двоеточия (`:`).

<a id="entry-5bc17cabbe1068"></a>

### `KEY_SEMICOLON`

Значение `59` · Перечисление `Key`

Клавиша точки с запятой (`;`).

<a id="entry-fb662c5bfbe0d1"></a>

### `KEY_LESS`

Значение `60` · Перечисление `Key`

Клавиша знака «меньше» (`<`).

<a id="entry-b85e8e2f0cd3d1"></a>

### `KEY_EQUAL`

Значение `61` · Перечисление `Key`

Клавиша знака равенства (`=`).

<a id="entry-2d296e96715294"></a>

### `KEY_GREATER`

Значение `62` · Перечисление `Key`

Клавиша знака «больше» (`>`).

<a id="entry-d9b3d0d1ba77a8"></a>

### `KEY_QUESTION`

Значение `63` · Перечисление `Key`

Клавиша со знаком вопроса (`?`).

<a id="entry-454453b2d7ec47"></a>

### `KEY_AT`

Значение `64` · Перечисление `Key` · keywords `commercial at`

Клавиша at (`@`).

<a id="entry-6a6de2f458f56c"></a>

### `KEY_A`

Значение `65` · Перечисление `Key`

Клавиша A.

<a id="entry-10d64f95138f0a"></a>

### `KEY_B`

Значение `66` · Перечисление `Key`

Клавиша B.

<a id="entry-b0d9fbd2a30243"></a>

### `KEY_C`

Значение `67` · Перечисление `Key`

Клавиша C.

<a id="entry-bd75c7db2b65cb"></a>

### `KEY_D`

Значение `68` · Перечисление `Key`

Клавиша D.

<a id="entry-c5f46ca30295be"></a>

### `KEY_E`

Значение `69` · Перечисление `Key`

Клавиша E.

<a id="entry-e9f57c881fb3c8"></a>

### `KEY_F`

Значение `70` · Перечисление `Key`

Клавиша F.

<a id="entry-de2d0096d689c3"></a>

### `KEY_G`

Значение `71` · Перечисление `Key`

Клавиша G.

<a id="entry-b0fafaad416faf"></a>

### `KEY_H`

Значение `72` · Перечисление `Key`

Клавиша H.

<a id="entry-135402b775fd3a"></a>

### `KEY_I`

Значение `73` · Перечисление `Key`

Клавиша I.

<a id="entry-36badee31384bd"></a>

### `KEY_J`

Значение `74` · Перечисление `Key`

Клавиша J.

<a id="entry-baddfc9e41d64e"></a>

### `KEY_K`

Значение `75` · Перечисление `Key`

Клавиша K.

<a id="entry-9c7b5ba54bc8bf"></a>

### `KEY_L`

Значение `76` · Перечисление `Key`

Клавиша L.

<a id="entry-da8ed1515cf57a"></a>

### `KEY_M`

Значение `77` · Перечисление `Key`

Клавиша M.

<a id="entry-c4143fd6486a16"></a>

### `KEY_N`

Значение `78` · Перечисление `Key`

Клавиша N.

<a id="entry-88e06d170ca3ed"></a>

### `KEY_O`

Значение `79` · Перечисление `Key`

Клавиша O.

<a id="entry-cb8da190dc316b"></a>

### `KEY_P`

Значение `80` · Перечисление `Key`

Клавиша P.

<a id="entry-126039af3c5082"></a>

### `KEY_Q`

Значение `81` · Перечисление `Key`

Клавиша Q.

<a id="entry-2344d006446ec0"></a>

### `KEY_R`

Значение `82` · Перечисление `Key`

Клавиша R.

<a id="entry-12c8b67a05c1d7"></a>

### `KEY_S`

Значение `83` · Перечисление `Key`

Клавиша S.

<a id="entry-3a14686ce506d8"></a>

### `KEY_T`

Значение `84` · Перечисление `Key`

Клавиша T.

<a id="entry-883bb0d4c9e05c"></a>

### `KEY_U`

Значение `85` · Перечисление `Key`

Клавиша U.

<a id="entry-555ff5218d7144"></a>

### `KEY_V`

Значение `86` · Перечисление `Key`

Клавиша V.

<a id="entry-9f969eb8e15bde"></a>

### `KEY_W`

Значение `87` · Перечисление `Key`

Клавиша W.

<a id="entry-babfc7d4cb3970"></a>

### `KEY_X`

Значение `88` · Перечисление `Key`

Клавиша X.

<a id="entry-2e0b90b54db7b0"></a>

### `KEY_Y`

Значение `89` · Перечисление `Key`

Клавиша Y.

<a id="entry-acfa0e8c8e104f"></a>

### `KEY_Z`

Значение `90` · Перечисление `Key`

Клавиша Z.

<a id="entry-e3625f5a97a822"></a>

### `KEY_BRACKETLEFT`

Значение `91` · Перечисление `Key` · keywords `open square bracket`

Клавиша левой скобки (`[`).

<a id="entry-12d84a422d6532"></a>

### `KEY_BACKSLASH`

Значение `92` · Перечисление `Key`

Клавиша обратной косой черты (Backslash key) (`\`).

<a id="entry-6345c412b5cd36"></a>

### `KEY_BRACKETRIGHT`

Значение `93` · Перечисление `Key` · keywords `close square bracket`

Клавиша правой скобки (`]`).

<a id="entry-7076fdb8de4664"></a>

### `KEY_ASCIICIRCUM`

Значение `94` · Перечисление `Key` · keywords `caret`

Клавиша курсора (`^`).

<a id="entry-9ef851fc03d401"></a>

### `KEY_UNDERSCORE`

Значение `95` · Перечисление `Key` · keywords `underline`

Клавиша подчеркивания (`_`).

<a id="entry-c24d88e1250221"></a>

### `KEY_QUOTELEFT`

Значение `96` · Перечисление `Key` · keywords `backtick, backquote`

Клавиша обратного апострофа (```).

<a id="entry-561b67b6631d39"></a>

### `KEY_BRACELEFT`

Значение `123` · Перечисление `Key` · keywords `open curly bracket`

Клавиша левой фигурной скобки (`{`).

<a id="entry-84cc400000fdbd"></a>

### `KEY_BAR`

Значение `124` · Перечисление `Key` · keywords `pipe`

Вертикальная черта или *pipe* (`|`).

<a id="entry-16e4e77219ce11"></a>

### `KEY_BRACERIGHT`

Значение `125` · Перечисление `Key` · keywords `close curly bracket`

Клавиша правой фигурной скобки (`}`).

<a id="entry-8a98d64e99043f"></a>

### `KEY_ASCIITILDE`

Значение `126` · Перечисление `Key`

Клавиша тильда (`~`).

<a id="entry-a0fb6a96c41347"></a>

### `KEY_YEN`

Значение `165` · Перечисление `Key`

Клавиша символа йены (`¥`).

<a id="entry-bde7503ab7bd4f"></a>

### `KEY_SECTION`

Значение `167` · Перечисление `Key` · keywords `silcrow`

Клавиша знака раздела (`§`).

<a id="entry-5d0b2bd9b457ed"></a>

### `KEY_CODE_MASK`

Значение `8388607` · Перечисление `KeyModifierMask` · Битовая маска `true`

Битовая маска со всеми включенными битами, кроме клавиш-модификаторов. Примените её для удаления модификаторов.


```
var keycode = KEY_A | KEY_MASK_SHIFT
keycode = keycode & KEY_CODE_MASK
print(keycode) # KEY_A
```

<a id="entry-3a905642d382db"></a>

### `KEY_MODIFIER_MASK`

Значение `2130706432` · Перечисление `KeyModifierMask` · Битовая маска `true`

Битовая маска со всеми включенными битами модификаторов. Примените её для изоляции модификаторов.


```
var keycode = KEY_A | KEY_MASK_SHIFT
keycode = keycode & KEY_MODIFIER_MASK
print(keycode) # KEY_MASK_SHIFT
```

<a id="entry-59434bd51d6f4c"></a>

### `KEY_MASK_CMD_OR_CTRL`

Значение `16777216` · Перечисление `KeyModifierMask` · Битовая маска `true`

Автоматически переназначается на `KEY_META` на macOS и на `KEY_CTRL` на других платформах, эта маска никогда не устанавливается в реальных событиях и должна использоваться только для сопоставления ключей.

<a id="entry-b76717ab9e7f50"></a>

### `KEY_MASK_SHIFT`

Значение `33554432` · Перечисление `KeyModifierMask` · Битовая маска `true`

Маска клавиши Shift.

<a id="entry-06e2e44e8a04ee"></a>

### `KEY_MASK_ALT`

Значение `67108864` · Перечисление `KeyModifierMask` · Битовая маска `true`

Маска клавиш Alr или Option (на macOS).

<a id="entry-21ca18eb526d28"></a>

### `KEY_MASK_META`

Значение `134217728` · Перечисление `KeyModifierMask` · Битовая маска `true`

Маска клавиш Command (на macOS) или Meta/Windows.

<a id="entry-d07d36e6cfe89d"></a>

### `KEY_MASK_CTRL`

Значение `268435456` · Перечисление `KeyModifierMask` · Битовая маска `true`

Маска управляющей клавиши.

<a id="entry-9d082e9711e473"></a>

### `KEY_MASK_KPAD`

Значение `536870912` · Перечисление `KeyModifierMask` · Битовая маска `true`

Маска клавиш цифровой клавиатуры.

<a id="entry-4e730ea5c05634"></a>

### `KEY_MASK_GROUP_SWITCH`

Значение `1073741824` · Перечисление `KeyModifierMask` · Битовая маска `true`

Маска клавиш группового переключатель.

<a id="entry-2820b9ac03f540"></a>

### `KEY_LOCATION_UNSPECIFIED`

Значение `0` · Перечисление `KeyLocation`

Используется для клавиш, которые появляются только один раз, или когда при сравнении не требуется различать ` LEFT` и `RIGHT ` версий.
Например, при использовании `InputEvent.is_match`, событие которые, имеет `KEY_LOCATION_UNSPECIFIED` будет соответствовать любому `KeyLocation` в переданном событии.

<a id="entry-64a4b39c8e2691"></a>

### `KEY_LOCATION_LEFT`

Значение `1` · Перечисление `KeyLocation`

Клавиша, которая находится слева от своего двойника.

<a id="entry-631d1a5aac968a"></a>

### `KEY_LOCATION_RIGHT`

Значение `2` · Перечисление `KeyLocation`

Клавиша, которая находится справа от своего двойника.

<a id="entry-042d0e2c65f9c0"></a>

### `MOUSE_BUTTON_NONE`

Значение `0` · Перечисление `MouseButton`

Значение перечисления, которое не соответствует ни одной кнопке мыши. Это используется для инициализации свойств `MouseButton` с помощью общего состояния.

<a id="entry-e5da92b66c6575"></a>

### `MOUSE_BUTTON_LEFT`

Значение `1` · Перечисление `MouseButton`

Основная кнопка мыши, обычно назначаемая левой кнопке.

<a id="entry-4ccd7a8e3098c9"></a>

### `MOUSE_BUTTON_RIGHT`

Значение `2` · Перечисление `MouseButton`

Дополнительная кнопка мыши, обычно назначаемая правой.

<a id="entry-0236c9be35f627"></a>

### `MOUSE_BUTTON_MIDDLE`

Значение `3` · Перечисление `MouseButton`

Средняя кнопка мыши.

<a id="entry-779a7da558491a"></a>

### `MOUSE_BUTTON_WHEEL_UP`

Значение `4` · Перечисление `MouseButton`

Прокрутка колеса мыши вверх.

<a id="entry-b057e8e242bb34"></a>

### `MOUSE_BUTTON_WHEEL_DOWN`

Значение `5` · Перечисление `MouseButton`

Прокрутка колесика мыши вниз.

<a id="entry-ebb89e2dd162e7"></a>

### `MOUSE_BUTTON_WHEEL_LEFT`

Значение `6` · Перечисление `MouseButton`

Левая кнопка колесика мыши (имеется только на некоторых мышах).

<a id="entry-ed9df5da86d05c"></a>

### `MOUSE_BUTTON_WHEEL_RIGHT`

Значение `7` · Перечисление `MouseButton`

Правая кнопка колесика мыши (есть только на некоторых мышах).

<a id="entry-94502a3d03475d"></a>

### `MOUSE_BUTTON_XBUTTON1`

Значение `8` · Перечисление `MouseButton`

Дополнительная кнопка мыши 1. Иногда присутствует, обычно по бокам мыши.

<a id="entry-0aab76c1af0a87"></a>

### `MOUSE_BUTTON_XBUTTON2`

Значение `9` · Перечисление `MouseButton`

Дополнительная кнопка мыши 2. Иногда присутствует, обычно по бокам мыши.

<a id="entry-a392b9ab14017f"></a>

### `MOUSE_BUTTON_MASK_LEFT`

Значение `1` · Перечисление `MouseButtonMask` · Битовая маска `true`

Маска основной кнопки мыши, обычно для левой кнопки.

<a id="entry-1f80c2b1d06b60"></a>

### `MOUSE_BUTTON_MASK_RIGHT`

Значение `2` · Перечисление `MouseButtonMask` · Битовая маска `true`

Маска дополнительной кнопки мыши, обычно для правой кнопки.

<a id="entry-ada68f57362563"></a>

### `MOUSE_BUTTON_MASK_MIDDLE`

Значение `4` · Перечисление `MouseButtonMask` · Битовая маска `true`

Маска средней кнопки мыши.

<a id="entry-29f38b0b1a2485"></a>

### `MOUSE_BUTTON_MASK_MB_XBUTTON1`

Значение `128` · Перечисление `MouseButtonMask` · Битовая маска `true`

Маска дополнительной кнопки мыши 1.

<a id="entry-d75276ba1521f5"></a>

### `MOUSE_BUTTON_MASK_MB_XBUTTON2`

Значение `256` · Перечисление `MouseButtonMask` · Битовая маска `true`

Маска дополнительной кнопки мыши 2.

<a id="entry-dca63c548e5f01"></a>

### `JOY_BUTTON_INVALID`

Значение `-1` · Перечисление `JoyButton`

Недопустимая кнопка игрового контроллера.

<a id="entry-8f7bff9f351f78"></a>

### `JOY_BUTTON_A`

Значение `0` · Перечисление `JoyButton`

Кнопка А игрового контроллера SDL. Соответствует нижней кнопке действия: Крестик на контроллерах Sony, А на контроллерах Xbox, B на контроллерах Nintendo.

<a id="entry-01b19d756133e6"></a>

### `JOY_BUTTON_B`

Значение `1` · Перечисление `JoyButton`

Кнопка B игрового контроллера SDL. Соответствует правой кнопке действия: Кружок на контроллерах Sony, B на контроллерах Xbox, A на контроллерах Nintendo.

<a id="entry-59acb0c140ebf5"></a>

### `JOY_BUTTON_X`

Значение `2` · Перечисление `JoyButton`

Кнопка X игрового контроллера SDL. Соответствует левой кнопке действия: Квадрат на контроллерах Sony, X на контроллерах Xbox, Y на контроллерах Nintendo.

<a id="entry-7d8edf5d7483dc"></a>

### `JOY_BUTTON_Y`

Значение `3` · Перечисление `JoyButton`

Кнопка Y игрового контроллера SDL. Соответствует верхней кнопке действия: Треугольник на контроллерах Sony, Y на контроллерах Xbox, X на контроллерах Nintendo.

<a id="entry-63e837d1ff25c9"></a>

### `JOY_BUTTON_BACK`

Значение `4` · Перечисление `JoyButton`

Кнопка возврата игрового контроллера SDL. Соответствует кнопкам: Выбор на контроллерах Sony, Возврат на Xbox, "-" на контроллерах Nintendo.

<a id="entry-ecc07a260cfd17"></a>

### `JOY_BUTTON_GUIDE`

Значение `5` · Перечисление `JoyButton`

Кнопка управления игрового контроллера SDL. Соответствует кнопкам Sony PS и Xbox Home.

<a id="entry-9896853573112f"></a>

### `JOY_BUTTON_START`

Значение `6` · Перечисление `JoyButton`

Кнопка запуска игрового контроллера SDL. Соответствует кнопкам: Настройки на контроллерах Sony, Меню на контроллерах Xbox, "+" на контроллерах Nintendo.

<a id="entry-219d8647273c2f"></a>

### `JOY_BUTTON_LEFT_STICK`

Значение `7` · Перечисление `JoyButton`

Левый стик игрового контроллера SDL. Соответствует кнопкам: L3 на Sony, L/LS на Xbox.

<a id="entry-704b213cf0c708"></a>

### `JOY_BUTTON_RIGHT_STICK`

Значение `8` · Перечисление `JoyButton`

Правый стик игрового контроллера SDL. Соответствует кнопкам: R3 на Sony, R/RS на Xbox.

<a id="entry-4142ca39359a06"></a>

### `JOY_BUTTON_LEFT_SHOULDER`

Значение `9` · Перечисление `JoyButton`

Левая плечевая кнопка игрового контроллера SDL. Соответствует кнопкам: L1 на Sony и LB на Xbox.

<a id="entry-0ba1f7210f6ecf"></a>

### `JOY_BUTTON_RIGHT_SHOULDER`

Значение `10` · Перечисление `JoyButton`

Правая плечевая кнопка игрового контроллера SDL. Соответствует кнопкам: R1 на Sony и RB на Xbox.

<a id="entry-66e6831c7d2c17"></a>

### `JOY_BUTTON_DPAD_UP`

Значение `11` · Перечисление `JoyButton`

Кнопка вверх на крестовине игрового контроллера.

<a id="entry-da0cf5256aef55"></a>

### `JOY_BUTTON_DPAD_DOWN`

Значение `12` · Перечисление `JoyButton`

Кнопка вниз на крестовине игрового контроллера.

<a id="entry-7be64cd0495d77"></a>

### `JOY_BUTTON_DPAD_LEFT`

Значение `13` · Перечисление `JoyButton`

Кнопка влево на крестовине игрового контроллера.

<a id="entry-67f647de50e0e4"></a>

### `JOY_BUTTON_DPAD_RIGHT`

Значение `14` · Перечисление `JoyButton`

Кнопка вправо на крестовине игрового контроллера.

<a id="entry-0cd0521d667619"></a>

### `JOY_BUTTON_MISC1`

Значение `15` · Перечисление `JoyButton`

Кнопка разное на игровом контроллере SDL. Соответствует кнопкам: поделиться на Xbox, микрофон на PS5, захват на Nintendo Switch.

<a id="entry-2fcb987556cf76"></a>

### `JOY_BUTTON_PADDLE1`

Значение `16` · Перечисление `JoyButton`

Игровой контроллер SDL paddle кнопка 1.

<a id="entry-03498936301bc3"></a>

### `JOY_BUTTON_PADDLE2`

Значение `17` · Перечисление `JoyButton`

Игровой контроллер SDL paddle кнопка 2.

<a id="entry-efb485bfcb6220"></a>

### `JOY_BUTTON_PADDLE3`

Значение `18` · Перечисление `JoyButton`

Игровой контроллер SDL paddle кнопка 3.

<a id="entry-2773b693ab46af"></a>

### `JOY_BUTTON_PADDLE4`

Значение `19` · Перечисление `JoyButton`

Игровой контроллер SDL paddle кнопка 4.

<a id="entry-fd80056549eb89"></a>

### `JOY_BUTTON_TOUCHPAD`

Значение `20` · Перечисление `JoyButton`

Кнопка сенсорной панели игрового контроллера SDL.

<a id="entry-3315ff83b264da"></a>

### `JOY_BUTTON_MISC2`

Значение `21` · Перечисление `JoyButton`

Дополнительная кнопка игрового контроллера SDL. Используется контроллерами Nintendo Switch 2 Pro и Horipad Steam.

<a id="entry-1b53b017d56338"></a>

### `JOY_BUTTON_MISC3`

Значение `22` · Перечисление `JoyButton`

Различные кнопки игрового контроллера SDL.

<a id="entry-d1b00051e87a45"></a>

### `JOY_BUTTON_MISC4`

Значение `23` · Перечисление `JoyButton`

Различные кнопки игрового контроллера SDL.

<a id="entry-ba64c2e95837b2"></a>

### `JOY_BUTTON_MISC5`

Значение `24` · Перечисление `JoyButton`

Различные кнопки игрового контроллера SDL.

<a id="entry-5ee2fdac554429"></a>

### `JOY_BUTTON_MISC6`

Значение `25` · Перечисление `JoyButton`

Различные кнопки игрового контроллера SDL.

<a id="entry-7e7d865f7bd7df"></a>

### `JOY_BUTTON_SDL_MAX`

Значение `26` · Перечисление `JoyButton`

Количество кнопок игрового контроллера SDL.

<a id="entry-744952ecf213a1"></a>

### `JOY_BUTTON_MAX`

Значение `128` · Перечисление `JoyButton`

Максимальное количество кнопок игрового контроллера, поддерживаемое движком. Фактический предел может быть ниже на определенных платформах:
- **Android:** До 36 кнопок.
- **Linux:** До 80 кнопок.
- **Windows** и **macOS:** До 128 кнопок.

<a id="entry-f3bb9dd3d51c2e"></a>

### `JOY_AXIS_INVALID`

Значение `-1` · Перечисление `JoyAxis`

Недопустимая ось игрового контроллера.

<a id="entry-a1e5547bef3286"></a>

### `JOY_AXIS_LEFT_X`

Значение `0` · Перечисление `JoyAxis`

Игровой контроллер, левый джойстик, ось X.

<a id="entry-21230ff934cfa1"></a>

### `JOY_AXIS_LEFT_Y`

Значение `1` · Перечисление `JoyAxis`

Игровой контроллер, левый джойстик, ось Y.

<a id="entry-6f5b539ff66acb"></a>

### `JOY_AXIS_RIGHT_X`

Значение `2` · Перечисление `JoyAxis`

Игровой контроллер, правый джойстик, ось X.

<a id="entry-78598a250e6f7d"></a>

### `JOY_AXIS_RIGHT_Y`

Значение `3` · Перечисление `JoyAxis`

Игровой контроллер, правый джойстик, ось Y.

<a id="entry-698ff98788dac0"></a>

### `JOY_AXIS_TRIGGER_LEFT`

Значение `4` · Перечисление `JoyAxis`

Левая ось триггера игрового контроллера.

<a id="entry-fe29ebcea00c81"></a>

### `JOY_AXIS_TRIGGER_RIGHT`

Значение `5` · Перечисление `JoyAxis`

Правая ось триггера игрового контроллера.

<a id="entry-4cf89d8049e472"></a>

### `JOY_AXIS_SDL_MAX`

Значение `6` · Перечисление `JoyAxis`

Количество осей игрового контроллера SDL.

<a id="entry-fe0f0fd0a067d1"></a>

### `JOY_AXIS_MAX`

Значение `10` · Перечисление `JoyAxis`

Максимальное количество игрового котроллера: OpenVR поддерживает до 5 Джойстиков, что в итоге дает 10 осей.

<a id="entry-5b60ef34aa8590"></a>

### `MIDI_MESSAGE_NONE`

Значение `0` · Перечисление `MIDIMessage`

Не соответствует ни одному MIDI-сообщению. Это значение по умолчанию для `InputEventMIDI.message`.

<a id="entry-c60007650d6d96"></a>

### `MIDI_MESSAGE_NOTE_OFF`

Значение `8` · Перечисление `MIDIMessage`

MIDI-сообщение отправляется при отпускании ноты.
**Примечание:** Не все MIDI-устройства отправляют это сообщение; некоторые могут отправлять `MIDI_MESSAGE_NOTE_ON` с `InputEventMIDI.velocity`, установленным на `0`.

<a id="entry-2fdac8d09ba783"></a>

### `MIDI_MESSAGE_NOTE_ON`

Значение `9` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое при нажатии на ноту.

<a id="entry-ae35c3614a4662"></a>

### `MIDI_MESSAGE_AFTERTOUCH`

Значение `10` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое для указания изменения давления при нажатии ноты, также называемое aftertouch.

<a id="entry-d61148dae419f2"></a>

### `MIDI_MESSAGE_CONTROL_CHANGE`

Значение `11` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое после изменения значения контроллера. В MIDI устройстве, контроллер — любое устройство, которое не проигрывает ноты. К ним могут относиться ползунки для регулировки громкости звука, регулировки баланса и панорамирования, а также переключатели и педали. Подробнее о них смотрите по ссылке: [General MIDI specification](https://en.wikipedia.org/wiki/General_MIDI#Controller_events).

<a id="entry-b39842e1393b0f"></a>

### `MIDI_MESSAGE_PROGRAM_CHANGE`

Значение `12` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое после изменения MIDI-устройством своего инструмента (также называется *программой* или *предустановкой*).

<a id="entry-fba0c3ee7a61d0"></a>

### `MIDI_MESSAGE_CHANNEL_PRESSURE`

Значение `13` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое для указания изменения давления для всего канала. Некоторые MIDI-устройства могут отправлять его вместо `MIDI_MESSAGE_AFTERTOUCH`.

<a id="entry-c523172a2795a7"></a>

### `MIDI_MESSAGE_PITCH_BEND`

Значение `14` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое после изменения значения питч-бендера, обычно колесиком, расположенным на MIDI-устройстве.

<a id="entry-738d0e1579bcef"></a>

### `MIDI_MESSAGE_SYSTEM_EXCLUSIVE`

Значение `240` · Перечисление `MIDIMessage`

Системное эксклюзивное сообщение MIDI (SysEx). Этот тип сообщения не является стандартным и во многом зависит от отправляющего его MIDI-устройства.
**Примечание:** Получение данных этого сообщения через [InputEventMIDI](type-InputEventMIDI.md) не реализовано.

<a id="entry-f3c3900974bd34"></a>

### `MIDI_MESSAGE_QUARTER_FRAME`

Значение `241` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое каждую четверть кадра для синхронизации подключенных MIDI-устройств. Связано с `MIDI_MESSAGE_TIMING_CLOCK`.
**Примечание:** Получение данных этого сообщения через [InputEventMIDI](type-InputEventMIDI.md) не реализовано.

<a id="entry-1c80c6ef81de4c"></a>

### `MIDI_MESSAGE_SONG_POSITION_POINTER`

Значение `242` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое для перехода на новую позицию в текущей секвенции или песне.
**Примечание:** Получение данных этого сообщения через [InputEventMIDI](type-InputEventMIDI.md) не реализовано.

<a id="entry-8e09cb41278cde"></a>

### `MIDI_MESSAGE_SONG_SELECT`

Значение `243` · Перечисление `MIDIMessage`

MIDI-сообщение отправлено для выбора последовательности или песни для воспроизведения.
**Примечание:** Получение данных этого сообщения из [InputEventMIDI](type-InputEventMIDI.md) не реализовано.

<a id="entry-ccc3955410cfe8"></a>

### `MIDI_MESSAGE_TUNE_REQUEST`

Значение `246` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое для запроса калибровки настройки. Используется в аналоговых синтезаторах. Большинству современных MIDI-устройств это сообщение не требуется.

<a id="entry-66d318dd1ac7e0"></a>

### `MIDI_MESSAGE_TIMING_CLOCK`

Значение `248` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое 24 раза после `MIDI_MESSAGE_QUARTER_FRAME`, для синхронизации подключенных MIDI-устройств.

<a id="entry-115127016bdfe9"></a>

### `MIDI_MESSAGE_START`

Значение `250` · Перечисление `MIDIMessage`

MIDI сообщение, отправляемое для запуска текущей последовательности или песни с начала.

<a id="entry-e26ca3946931de"></a>

### `MIDI_MESSAGE_CONTINUE`

Значение `251` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое для возобновления воспроизведения с того момента, когда текущая секвенция или песня была приостановлена.

<a id="entry-cc0ac427c8eb71"></a>

### `MIDI_MESSAGE_STOP`

Значение `252` · Перечисление `MIDIMessage`

MIDI-сообщение отправляется для приостановки текущей последовательности или песни.

<a id="entry-bf8f5043c0b3a9"></a>

### `MIDI_MESSAGE_ACTIVE_SENSING`

Значение `254` · Перечисление `MIDIMessage`

MIDI-сообщение, многократно отправляемое во время бездействия MIDI-устройства для того, чтобы сообщить приемнику, что связь поддерживается. Большинство MIDI-устройств это сообщение не отправляется.

<a id="entry-57838f98dcedad"></a>

### `MIDI_MESSAGE_SYSTEM_RESET`

Значение `255` · Перечисление `MIDIMessage`

MIDI-сообщение, отправляемое для возврата MIDI-устройства в состояние по умолчанию, как если бы оно было только что включено. Его нельзя отправлять, когда MIDI-устройство включено.

<a id="entry-d9e2785f5fb2de"></a>

### `OK`

Значение `0` · Перечисление `Error`

Методы, возвращающие `Error`, возвращают `OK`, когда ошибок не произошло.
Поскольку `OK` имеет значение `0`, а все остальные константы ошибок являются положительными целыми числами, его также можно использовать в булевых проверках.


```
var error = method_that_returns_error()
if error != OK:
	printerr("Failure!")

#Или, в качестве альтернативы:
if error:
	printerr("Still failing!")
```


**Примечание:** Многие функции не возвращают код ошибки, но выводят сообщения об ошибках на стандартный вывод.

<a id="entry-962778178417bd"></a>

### `FAILED`

Значение `1` · Перечисление `Error`

Общая ошибка.

<a id="entry-fee7629aa19bbf"></a>

### `ERR_UNAVAILABLE`

Значение `2` · Перечисление `Error`

Ошибка "Недоступно".

<a id="entry-c08e84e52fff6e"></a>

### `ERR_UNCONFIGURED`

Значение `3` · Перечисление `Error`

Ошибка "Не настроено".

<a id="entry-8a043386bc9fc8"></a>

### `ERR_UNAUTHORIZED`

Значение `4` · Перечисление `Error`

Ошибка "Не авторизовано".

<a id="entry-dcc6970b90903e"></a>

### `ERR_PARAMETER_RANGE_ERROR`

Значение `5` · Перечисление `Error`

Ошибка диапазона параметров.

<a id="entry-def3a2ed0f78c7"></a>

### `ERR_OUT_OF_MEMORY`

Значение `6` · Перечисление `Error`

Ошибка нехватки памяти (OOM).

<a id="entry-a380501c4dc70c"></a>

### `ERR_FILE_NOT_FOUND`

Значение `7` · Перечисление `Error`

Ошибка "Файл: Не найден".

<a id="entry-7b663be6c50d53"></a>

### `ERR_FILE_BAD_DRIVE`

Значение `8` · Перечисление `Error`

Ошибка "Файл: Недопустимый диск".

<a id="entry-12e7ac3214b1cc"></a>

### `ERR_FILE_BAD_PATH`

Значение `9` · Перечисление `Error`

Ошибка "Файл: Неверный путь".

<a id="entry-48bfffb160ed1f"></a>

### `ERR_FILE_NO_PERMISSION`

Значение `10` · Перечисление `Error`

Ошибка "Файл: Нет разрешения".

<a id="entry-f5cb3cb124204d"></a>

### `ERR_FILE_ALREADY_IN_USE`

Значение `11` · Перечисление `Error`

Ошибка "Файл: Уже используется".

<a id="entry-3c3ad43815230e"></a>

### `ERR_FILE_CANT_OPEN`

Значение `12` · Перечисление `Error`

Ошибка "Файл: Невозможно открыть".

<a id="entry-5e56cdd045c08d"></a>

### `ERR_FILE_CANT_WRITE`

Значение `13` · Перечисление `Error`

Ошибка "Файл: Невозможно записать".

<a id="entry-d618947daa5932"></a>

### `ERR_FILE_CANT_READ`

Значение `14` · Перечисление `Error`

Ошибка "Файл: Невозможно прочитать".

<a id="entry-e0015bc5b98b8a"></a>

### `ERR_FILE_UNRECOGNIZED`

Значение `15` · Перечисление `Error`

Ошибка "Файл: Не распознан".

<a id="entry-9778ac204721a5"></a>

### `ERR_FILE_CORRUPT`

Значение `16` · Перечисление `Error`

Ошибка "Файл: Повреждён".

<a id="entry-85909e484e5759"></a>

### `ERR_FILE_MISSING_DEPENDENCIES`

Значение `17` · Перечисление `Error`

Ошибка "Файл: Отсутствуют зависимости".

<a id="entry-310f1110fe6f66"></a>

### `ERR_FILE_EOF`

Значение `18` · Перечисление `Error`

Ошибка "Файл: Конец файла (EOF)".

<a id="entry-b9dd243132772a"></a>

### `ERR_CANT_OPEN`

Значение `19` · Перечисление `Error`

Ошибка "Невозможно открыть".

<a id="entry-efccd0a9f1f5ea"></a>

### `ERR_CANT_CREATE`

Значение `20` · Перечисление `Error`

Ошибка "Невозможно создать".

<a id="entry-dec16b4c114199"></a>

### `ERR_QUERY_FAILED`

Значение `21` · Перечисление `Error`

Ошибка "Не удалось выполнить запрос".

<a id="entry-4c738c68673e07"></a>

### `ERR_ALREADY_IN_USE`

Значение `22` · Перечисление `Error`

Ошибка "Уже используется".

<a id="entry-63d67e63725c80"></a>

### `ERR_LOCKED`

Значение `23` · Перечисление `Error`

Ошибка "Заблокировано".

<a id="entry-1d9475b40e5092"></a>

### `ERR_TIMEOUT`

Значение `24` · Перечисление `Error`

Ошибка "Время ожидания истекло".

<a id="entry-0883d86621d158"></a>

### `ERR_CANT_CONNECT`

Значение `25` · Перечисление `Error`

Ошибка "Невозможно подключиться".

<a id="entry-f401b822381042"></a>

### `ERR_CANT_RESOLVE`

Значение `26` · Перечисление `Error`

Ошибка "Невозможно разрешить".

<a id="entry-822f5845d6fdc9"></a>

### `ERR_CONNECTION_ERROR`

Значение `27` · Перечисление `Error`

Ошибка подключения.

<a id="entry-f38ec2f6961f19"></a>

### `ERR_CANT_ACQUIRE_RESOURCE`

Значение `28` · Перечисление `Error`

Ошибка "Невозможно получить ресурс".

<a id="entry-e4339444c1b3b2"></a>

### `ERR_CANT_FORK`

Значение `29` · Перечисление `Error`

Ошибка «Невозможно разветвить процесс».

<a id="entry-90d5f2b2e72a49"></a>

### `ERR_INVALID_DATA`

Значение `30` · Перечисление `Error`

Ошибка неверных данных.

<a id="entry-4422c4dbea11bf"></a>

### `ERR_INVALID_PARAMETER`

Значение `31` · Перечисление `Error`

Ошибка неверного параметра.

<a id="entry-d663d9df11cee4"></a>

### `ERR_ALREADY_EXISTS`

Значение `32` · Перечисление `Error`

Ошибка "Уже существует".

<a id="entry-4208e24a880df1"></a>

### `ERR_DOES_NOT_EXIST`

Значение `33` · Перечисление `Error`

Ошибка "Не существует".

<a id="entry-ea1df8dd0df3e9"></a>

### `ERR_DATABASE_CANT_READ`

Значение `34` · Перечисление `Error`

База данных: Ошибка чтения.

<a id="entry-6c8e0c06ce4a20"></a>

### `ERR_DATABASE_CANT_WRITE`

Значение `35` · Перечисление `Error`

База данных: Ошибка записи.

<a id="entry-251a1b8651a887"></a>

### `ERR_COMPILATION_FAILED`

Значение `36` · Перечисление `Error`

Ошибка компиляции.

<a id="entry-08d4fee9d8d0c9"></a>

### `ERR_METHOD_NOT_FOUND`

Значение `37` · Перечисление `Error`

Ошибка "Метод не найден".

<a id="entry-63c294d1dff2b7"></a>

### `ERR_LINK_FAILED`

Значение `38` · Перечисление `Error`

Ошибка линковки.

<a id="entry-d4e841c3a63ccc"></a>

### `ERR_SCRIPT_FAILED`

Значение `39` · Перечисление `Error`

Ошибка при выполнении скрипта.

<a id="entry-19387ec1bb5f19"></a>

### `ERR_CYCLIC_LINK`

Значение `40` · Перечисление `Error`

Ошибка циклической ссылки (цикл импорта).

<a id="entry-8c7bb2ff722450"></a>

### `ERR_INVALID_DECLARATION`

Значение `41` · Перечисление `Error`

Ошибка "Недопустимое определение".

<a id="entry-f94892231f9d16"></a>

### `ERR_DUPLICATE_SYMBOL`

Значение `42` · Перечисление `Error`

Ошибка "Повторяющийся символ".

<a id="entry-faa87c555aa942"></a>

### `ERR_PARSE_ERROR`

Значение `43` · Перечисление `Error`

Ошибка синтаксического разбора.

<a id="entry-a1d8858798b1e6"></a>

### `ERR_BUSY`

Значение `44` · Перечисление `Error`

Ошибка "Занято".

<a id="entry-15c70639719bf0"></a>

### `ERR_SKIP`

Значение `45` · Перечисление `Error`

Ошибка "Пропущено".

<a id="entry-f55bef763d0d1e"></a>

### `ERR_HELP`

Значение `46` · Перечисление `Error`

Ошибка при получении справки. Служит для внутреннего использования при передаче `--version` или `--help` в качестве опций исполняемого файла.

<a id="entry-047130228a9b5a"></a>

### `ERR_BUG`

Значение `47` · Перечисление `Error`

Ошибка, вызванная проблемой реализации метода.
**Примечание:** Если встроенный метод возвращает этот код, пожалуйста, откройте проблему на [трекере проблем GitHub](https://github.com/godotengine/godot/issues).

<a id="entry-2d13181c0e68f1"></a>

### `ERR_PRINTER_ON_FIRE`

Значение `48` · Перечисление `Error`

Ошибка "Принтер загорелся" (это пасхалка, ни один встроенный метод не возвращает этот код ошибки).

<a id="entry-ca4e99e313c955"></a>

### `PROPERTY_HINT_NONE`

Значение `0` · Перечисление `PropertyHint`

Для данного свойства нет подсказки для редактора. Однако строка подсказки всё равно считывается, и её можно использовать для указания суффикса для свойства, не имеющего ограничения диапазона (см. описание константы `PROPERTY_HINT_RANGE`).

<a id="entry-1f8814c7c16392"></a>

### `PROPERTY_HINT_RANGE`

Значение `1` · Перечисление `PropertyHint`

Подсказка указывает, что свойство типа [int](type-int.md), [float](type-float.md) или упакованный/типизированный [Array](type-Array.md), содержащий типы [int](type-int.md) или [float](type-float.md), должно находиться в диапазоне, указанном в строке подсказки `"min,max"` или `"min,max,step"`. Строка подсказки может дополнительно включать `"or_greater"` и/или `"or_less"`, чтобы разрешить ручной ввод значений, превышающих или не превышающих минимальное значение соответственно.
**Пример:** `"-360,360,1,or_greater,or_less"`.
Кроме того, можно добавить другие ключевые слова: `"exp"` для редактирования диапазона в экспоненциальных значениях, `"radians_as_degrees"` для редактирования углов в радианах в градусах (значения диапазона также указываются в градусах), `"degrees"` для указания угла, `"prefer_slider"` для отображения ползунка для целых чисел, `"hide_control"` для скрытия ползунка или стрелок вверх-вниз и `"suffix:px/s"` для отображения суффикса, указывающего единицу измерения значения (например, `px/s` для пикселей в секунду).

<a id="entry-736468a87f6e40"></a>

### `PROPERTY_HINT_ENUM`

Значение `2` · Перечисление `PropertyHint`

Подсказка указывает, что свойство типа [int](type-int.md), [String](type-String.md) или [StringName](type-StringName.md) представляет собой перечисляемое значение, которое нужно выбрать из списка, указанного в строке подсказки.
Строка подсказки представляет собой список имен, разделенных запятыми, например, `"Hello,Something,Else"`. Пробелы **не** удаляются с обоих концов имени. Для целочисленных свойств первое имя в списке имеет значение 0, следующее — 1 и так далее. Явные значения также можно указать, добавив к имени `:integer`, например, `"Zero,One,Three:3,Four,Six:6"`.

<a id="entry-0f8e98f45ac385"></a>

### `PROPERTY_HINT_ENUM_SUGGESTION`

Значение `3` · Перечисление `PropertyHint`

Подсказка указывает, что свойство типа [String](type-String.md) или [StringName](type-StringName.md) может представлять собой перечисляемое значение, которое можно выбрать из списка, указанного в строке подсказки, например, `"Hello,Something,Else"`. Подробнее см. `PROPERTY_HINT_ENUM`.
В отличие от `PROPERTY_HINT_ENUM`, свойство с этой подсказкой по-прежнему принимает произвольные значения и может быть пустым. Список значений служит для предложения возможных значений.

<a id="entry-f1faedad863d16"></a>

### `PROPERTY_HINT_EXP_EASING`

Значение `4` · Перечисление `PropertyHint`

Указывает на то, что свойство типа [float](type-float.md) следует редактировать с помощью редактора кривых, отображающего функцию экспоненциального сглаживания. Строка подсказки может включать `"attenuation"` для горизонтального переворота кривой и/или `"positive_only"` для исключения сглаживания на входе/выходе и ограничения значений значением больше или равным нулю. Это отображается иначе, чем свойство, использующее `PROPERTY_HINT_RANGE` с ключевым словом `"exp"`, поскольку оно редактируется ползунком, а не редактором кривых.

<a id="entry-10bd3e3caa02c1"></a>

### `PROPERTY_HINT_LINK`

Значение `5` · Перечисление `PropertyHint`

Указывает на то, что свойство вектора должно позволять связывать его компоненты. Например, это позволяет редактировать `Vector2.x` и `Vector2.y` одновременно. Эта подсказка поддерживается для [Vector2](type-Vector2.md), [Vector2i](type-Vector2i.md), [Vector3](type-Vector3.md), [Vector3i](type-Vector3i.md), [Vector4](type-Vector4.md) и [Vector4i](type-Vector4i.md). Строка подсказки может использоваться для указания суффикса, обозначающего единицу измерения каждого значения, с помощью синтаксиса `"suffix:px/s"`.

<a id="entry-9f6fc508593815"></a>

### `PROPERTY_HINT_FLAGS`

Значение `6` · Перечисление `PropertyHint`

Подсказка указывает, что свойство типа [int](type-int.md) представляет собой битовую маску с именованными битовыми флагами.
Строка подсказки представляет собой список имен, разделенных запятыми, например, `"Bit0,Bit1,Bit2,Bit3"`. Пробелы **не** удаляются с обоих концов имени. Первое имя в списке имеет значение 1, следующее — 2, затем 4, 8, 16 и так далее. Явные значения также можно указать, добавив к имени `:integer`, например, `"A:4,B:8,C:16"`. Вы также можете комбинировать несколько флагов (`"A:4,B:8,AB:12,C:16"`).
**Примечание:** Значение флага должно быть не менее `1` и не более `2 ** 32 - 1`.
**Примечание:** В отличие от `PROPERTY_HINT_ENUM`, предыдущее явное значение не учитывается. Для подсказки `"A:16,B,C"` A равно 16, B равно 2, C равно 4.

<a id="entry-986cc969366306"></a>

### `PROPERTY_HINT_LAYERS_2D_RENDER`

Значение `7` · Перечисление `PropertyHint`

Указывает, что свойство [int](type-int.md) является битовой маской, использующей необязательно именованные слои 2D-рендеринга.

<a id="entry-6db9bb1fa92461"></a>

### `PROPERTY_HINT_LAYERS_2D_PHYSICS`

Значение `8` · Перечисление `PropertyHint`

Указывает, что свойство [int](type-int.md) является битовой маской, использующей необязательно именованные 2D-физические слои.

<a id="entry-a94d258f0724a7"></a>

### `PROPERTY_HINT_LAYERS_2D_NAVIGATION`

Значение `9` · Перечисление `PropertyHint`

Указывает, что свойство [int](type-int.md) является битовой маской, использующей необязательно именованные слои 2D-навигации.

<a id="entry-22c57b61388a65"></a>

### `PROPERTY_HINT_LAYERS_3D_RENDER`

Значение `10` · Перечисление `PropertyHint`

Указывает, что свойство [int](type-int.md) является битовой маской, использующей необязательно именованные слои 3D-рендеринга.

<a id="entry-840f4f87ba16e1"></a>

### `PROPERTY_HINT_LAYERS_3D_PHYSICS`

Значение `11` · Перечисление `PropertyHint`

Указывает, что свойство [int](type-int.md) является битовой маской, использующей необязательно именованные слои 3D-физики.

<a id="entry-60e5db3a1ea0d0"></a>

### `PROPERTY_HINT_LAYERS_3D_NAVIGATION`

Значение `12` · Перечисление `PropertyHint`

Указывает, что свойство [int](type-int.md) является битовой маской, использующей необязательно именованные слои 3D-навигации.

<a id="entry-a2dfc65cef22d2"></a>

### `PROPERTY_HINT_LAYERS_AVOIDANCE`

Значение `37` · Перечисление `PropertyHint`

Указывает, что целочисленное свойство является битовой маской, используя необязательно именованные слои избегания в навигации.

<a id="entry-c0a28e4503b7fa"></a>

### `PROPERTY_HINT_FILE`

Значение `13` · Перечисление `PropertyHint`

Подсказка, что свойство [String](type-String.md) представляет собой путь к файлу. При его редактировании откроется диалоговое окно для выбора пути. Строка подсказки может представлять собой набор фильтров с подстановочными знаками, например, `"*.png,*.jpg"`. По умолчанию файл будет сохранён как UID (если он доступен). Вы можете использовать методы [ResourceUID](type-ResourceUID.md), чтобы преобразовать его обратно в путь. Для сохранения необработанного пути используйте `PROPERTY_HINT_FILE_PATH`.

<a id="entry-f850ef61f2474a"></a>

### `PROPERTY_HINT_DIR`

Значение `14` · Перечисление `PropertyHint`

Указывает, что свойство [String](type-String.md) — это путь к каталогу. При его редактировании откроется диалоговое окно файла для выбора пути.

<a id="entry-cb9fb8a59e9f96"></a>

### `PROPERTY_HINT_GLOBAL_FILE`

Значение `15` · Перечисление `PropertyHint`

Указывает, что свойство [String](type-String.md) является абсолютным путем к файлу вне папки проекта. При его редактировании откроется диалоговое окно для выбора пути. Подсказка может быть набором фильтров с подстановочными знаками, например `"*.png,*.jpg"`.

<a id="entry-a84b0d5b8c83d0"></a>

### `PROPERTY_HINT_GLOBAL_DIR`

Значение `16` · Перечисление `PropertyHint`

Указывает, что свойство [String](type-String.md) — это абсолютный путь к каталогу вне папки проекта. При его редактировании откроется диалоговое окно файла для выбора пути.

<a id="entry-74bcfd68f0496b"></a>

### `PROPERTY_HINT_RESOURCE_TYPE`

Значение `17` · Перечисление `PropertyHint`

Указывает, что свойство является экземпляром типа, производного от [Resource](type-Resource.md), опционально указываемого через строку подсказки (например, `"Texture2D"`). При его редактировании отобразится всплывающее меню допустимых типов ресурсов для создания экземпляра.

<a id="entry-82b633ff3f293e"></a>

### `PROPERTY_HINT_MULTILINE_TEXT`

Значение `18` · Перечисление `PropertyHint`

Подсказка указывает, что свойство [String](type-String.md) содержит текст с переносами строк. При его редактировании появится текстовое поле ввода, куда можно вводить переносы строк.
Строку подсказки можно установить на `"monospace"`, чтобы принудительно использовать моноширинный шрифт в поле ввода.
Если задана строка подсказки `"no_wrap"`, поле ввода не будет переносить строки по границам, вместо этого область будет прокручиваться.

<a id="entry-13ff4312b51fe7"></a>

### `PROPERTY_HINT_EXPRESSION`

Значение `19` · Перечисление `PropertyHint`

Указывает, что свойство [String](type-String.md) является [Expression](type-Expression.md).

<a id="entry-71c3d7404abf39"></a>

### `PROPERTY_HINT_PLACEHOLDER_TEXT`

Значение `20` · Перечисление `PropertyHint`

Указывает, что свойство [String](type-String.md) должно отображать текст-заполнитель в своем поле ввода, если оно пустое. Строка подсказки — это текст-заполнитель для использования.

<a id="entry-db9e994960bde3"></a>

### `PROPERTY_HINT_COLOR_NO_ALPHA`

Значение `21` · Перечисление `PropertyHint`

Подсказка о том, что свойство [Color](type-Color.md) следует редактировать, не влияя на его прозрачность (`Color.a` не подлежит редактированию).

<a id="entry-7ce511be4547b4"></a>

### `PROPERTY_HINT_OBJECT_ID`

Значение `22` · Перечисление `PropertyHint`

Указывает, что значение свойства - это объект, представленный как ID объекта, тип которого указан в строке подсказки. Используется отладчиком.

<a id="entry-7168a82e96834c"></a>

### `PROPERTY_HINT_TYPE_STRING`

Значение `23` · Перечисление `PropertyHint`

Если свойство имеет тип [String](type-String.md), подсказывает, что оно представляет определённый тип (класс). Это позволяет выбирать тип из диалога создания. Свойство будет хранить выбранный тип в виде строки.
Если свойство имеет тип [Array](type-Array.md), подсказывает редактору, как отображать элементы. В `hint_string` вложенные типы должны кодироваться с помощью `":"` и `"/"`.
Если свойство имеет тип [Dictionary](type-Dictionary.md), подсказывает редактору, как отображать элементы. `hint_string` формируется так же, как для [Array](type-Array.md), но ключ и значение разделяются символом `";"`.



```gdscript
# Массив элементов типа elem_type.
hint_string = "%d:" % [elem_type]
hint_string = "%d/%d:%s" % [elem_type, elem_hint, elem_hint_string]
# Двумерный массив элементов типа elem_type (массив массивов элементов типа elem_type).
hint_string = "%d:%d:" % [TYPE_ARRAY, elem_type]
hint_string = "%d:%d/%d:%s" % [TYPE_ARRAY, elem_type, elem_hint, elem_hint_string]
# Трёхмерный массив элементов типа elem_type (массив массивов массивов элементов типа elem_type).
hint_string = "%d:%d:%d:" % [TYPE_ARRAY, TYPE_ARRAY, elem_type]
hint_string = "%d:%d:%d/%d:%s" % [TYPE_ARRAY, TYPE_ARRAY, elem_type, elem_hint, elem_hint_string]
```




```csharp
//Массив элементов типа elemType.
hintString = $"{elemType:D}:";
hintString = $"{elemType:D}/{elemHint:D}:{elemHintString}";
// Двумерный массив элементов типа elemType (массив массивов элементов типа elemType).
hintString = $"{Variant.Type.Array:D}:{elemType:D}:";
hintString = $"{Variant.Type.Array:D}:{elemType:D}/{elemHint:D}:{elemHintString}";
// Трёхмерный массив элементов типа elemType (массив массивов массивов элементов типа elemType).
hintString = $"{Variant.Type.Array:D}:{Variant.Type.Array:D}:{elemType:D}:";
hintString = $"{Variant.Type.Array:D}:{Variant.Type.Array:D}:{elemType:D}/{elemHint:D}:{elemHintString}";
```



**Примеры:**



```gdscript
hint_string = "%d:" % [TYPE_INT] # Array of integers.
hint_string = "%d/%d:1,10,1" % [TYPE_INT, PROPERTY_HINT_RANGE] # Массив целых чисел (в диапазоне от 1 до 10).
hint_string = "%d/%d:Zero,One,Two" % [TYPE_INT, PROPERTY_HINT_ENUM] # Массив целых чисел (перечисление).
hint_string = "%d/%d:Zero,One,Three:3,Six:6" % [TYPE_INT, PROPERTY_HINT_ENUM] # Массив целых чисел (перечисление).
hint_string = "%d/%d:*.png" % [TYPE_STRING, PROPERTY_HINT_FILE] # Массив строк (путей к файлам).
hint_string = "%d/%d:Texture2D" % [TYPE_OBJECT, PROPERTY_HINT_RESOURCE_TYPE] # Массив текстур.

hint_string = "%d:%d:" % [TYPE_ARRAY, TYPE_FLOAT] # Двумерный массив плавающих точек.
hint_string = "%d:%d/%d:" % [TYPE_ARRAY, TYPE_STRING, PROPERTY_HINT_MULTILINE_TEXT] # Двумерный массив многострочных строк.
hint_string = "%d:%d/%d:-1,1,0.1" % [TYPE_ARRAY, TYPE_FLOAT, PROPERTY_HINT_RANGE] # Двумерный массив чисел с плавающей запятой (в диапазоне от -1 до 1).
hint_string = "%d:%d/%d:Texture2D" % [TYPE_ARRAY, TYPE_OBJECT, PROPERTY_HINT_RESOURCE_TYPE] # Двумерный массив текстур.
```




```csharp
hintString = $"{Variant.Type.Int:D}/{PropertyHint.Range:D}:1,10,1"; // Массив целых чисел (в диапазоне от 1 до 10).
hintString = $"{Variant.Type.Int:D}/{PropertyHint.Enum:D}:Zero,One,Two"; // Массив целых чисел (перечисление).
hintString = $"{Variant.Type.Int:D}/{PropertyHint.Enum:D}:Zero,One,Three:3,Six:6"; // Массив целых чисел (перечисление).
hintString = $"{Variant.Type.String:D}/{PropertyHint.File:D}:*.png"; // Массив строк (путей к файлам).
hintString = $"{Variant.Type.Object:D}/{PropertyHint.ResourceType:D}:Texture2D"; // Массив текстур.

hintString = $"{Variant.Type.Array:D}:{Variant.Type.Float:D}:"; // Двумерный массив плавающих точек.
hintString = $"{Variant.Type.Array:D}:{Variant.Type.String:D}/{PropertyHint.MultilineText:D}:"; // Двумерный массив многострочных строк.
hintString = $"{Variant.Type.Array:D}:{Variant.Type.Float:D}/{PropertyHint.Range:D}:-1,1,0.1"; // Двумерный массив чисел с плавающей запятой (в диапазоне от -1 до 1).
hintString = $"{Variant.Type.Array:D}:{Variant.Type.Object:D}/{PropertyHint.ResourceType:D}:Texture2D"; // Двумерный массив текстур.
```



**Примечание:** Завершающее двоеточие обязательно для корректного определения встроенных типов.

<a id="entry-e50f17d691b636"></a>

### `PROPERTY_HINT_NODE_PATH_TO_EDITED_NODE`

Значение `24` · Перечисление `PropertyHint`

**deprecated** Эта подсказка не используется движком.

<a id="entry-cb3251ce4c88bc"></a>

### `PROPERTY_HINT_OBJECT_TOO_BIG`

Значение `25` · Перечисление `PropertyHint`

Указывает, что обьект слишком большой для отправки через отладчик.

<a id="entry-c6a5fefc8793ad"></a>

### `PROPERTY_HINT_NODE_PATH_VALID_TYPES`

Значение `26` · Перечисление `PropertyHint`

Подсказка о том, что строка подсказки указывает допустимые типы узлов для свойства типа [NodePath](type-NodePath.md).

<a id="entry-d3099b7af61987"></a>

### `PROPERTY_HINT_SAVE_FILE`

Значение `27` · Перечисление `PropertyHint`

Подсказка, что свойство [String](type-String.md) является путем к файлу. При его редактировании откроется диалоговое окно для выбора пути сохранения файла. Диалоговое окно имеет доступ к каталогу проекта. Строка подсказки может быть набором фильтров с подстановочными знаками, например `"*.png,*.jpg"`. См. также `FileDialog.filters`.

<a id="entry-ef3c821ffc07b0"></a>

### `PROPERTY_HINT_GLOBAL_SAVE_FILE`

Значение `28` · Перечисление `PropertyHint`

Подсказка, что свойство [String](type-String.md) является путем к файлу. При его редактировании откроется диалоговое окно для выбора пути сохранения файла. Диалоговое окно имеет доступ ко всей файловой системе. Строка подсказки может быть набором фильтров с подстановочными знаками, например `"*.png,*.jpg"`. См. также `FileDialog.filters`.

<a id="entry-4afff3fcb21657"></a>

### `PROPERTY_HINT_INT_IS_OBJECTID`

Значение `29` · Перечисление `PropertyHint`

**deprecated** Эта подсказка не используется движком.

<a id="entry-156bceb5a6c40b"></a>

### `PROPERTY_HINT_INT_IS_POINTER`

Значение `30` · Перечисление `PropertyHint`

Подсказывает, что свойство [int](type-int.md) является указателем. Используется GDExtension.

<a id="entry-7da1fe7128bc49"></a>

### `PROPERTY_HINT_ARRAY_TYPE`

Значение `31` · Перечисление `PropertyHint`

Указывает, что свойство представляет собой [Array](type-Array.md) с сохраненным типом, указанным в строке подсказки. Строка подсказки содержит тип массива (например, `"String"`).
Используйте формат строки подсказки из `PROPERTY_HINT_TYPE_STRING` для большего контроля над сохраненным типом.

<a id="entry-203c6d2c897bb0"></a>

### `PROPERTY_HINT_DICTIONARY_TYPE`

Значение `38` · Перечисление `PropertyHint`

Указывает, что свойство представляет собой [Dictionary](type-Dictionary.md) с сохраненными типами, указанными в строке подсказки. Строка подсказки содержит типы ключа и значения, разделенные точкой с запятой (например, `"int;String"`).
Используйте формат строки подсказки из `PROPERTY_HINT_TYPE_STRING` для большего контроля над сохраненными типами.

<a id="entry-76f0b629e458ad"></a>

### `PROPERTY_HINT_LOCALE_ID`

Значение `32` · Перечисление `PropertyHint`

Подсказки, что строковое свойство — это код локали. При его редактировании откроется диалоговое окно локали для выбора языка и страны.

<a id="entry-3bc3b896797672"></a>

### `PROPERTY_HINT_LOCALIZABLE_STRING`

Значение `33` · Перечисление `PropertyHint`

Подсказки, что свойство словаря — это карта перевода строк. Ключи словаря — это коды локалей, а значения — это переведенные строки.

<a id="entry-1a43dc982e6497"></a>

### `PROPERTY_HINT_NODE_TYPE`

Значение `34` · Перечисление `PropertyHint`

Подсказки, что свойство является экземпляром типа, производного от [Node](type-Node.md), опционально указываемого через строку подсказки (например, `"Node2D"`). При его редактировании отобразится диалоговое окно для выбора узла из сцены.

<a id="entry-0f50d9e92bf5db"></a>

### `PROPERTY_HINT_HIDE_QUATERNION_EDIT`

Значение `35` · Перечисление `PropertyHint`

Подсказка о том, что свойство кватерниона должно отключать временный редактор Эйлера.

<a id="entry-e5850687f66442"></a>

### `PROPERTY_HINT_PASSWORD`

Значение `36` · Перечисление `PropertyHint`

Указывает, что строковое свойство является паролем и каждый символ заменяется секретным символом.

<a id="entry-2172a112f742e7"></a>

### `PROPERTY_HINT_TOOL_BUTTON`

Значение `39` · Перечисление `PropertyHint`

Подсказки, что свойство [Callable](type-Callable.md) должно отображаться как кнопка, на которую можно нажать. При нажатии кнопки вызывается вызываемый объект. Строка подсказки указывает текст кнопки и, при необходимости, значок из типа темы `"EditorIcons"`.


```
"Click me!" - A button with the text "Click me!" and the default "Callable" icon.
"Click me!,ColorRect" - A button with the text "Click me!" and the "ColorRect" icon.
```


**Примечание:** [Callable](type-Callable.md) не может быть правильно сериализован (serialized) и сохранен в файле, поэтому рекомендуется использовать `PROPERTY_USAGE_EDITOR` вместо `PROPERTY_USAGE_DEFAULT`.

<a id="entry-b9b97bd9bee25e"></a>

### `PROPERTY_HINT_ONESHOT`

Значение `40` · Перечисление `PropertyHint`

Подсказки о том, что свойство будет изменено само по себе после настройки, например `AudioStreamPlayer.playing` или `GPUParticles3D.emitting`.

<a id="entry-80fbb313b7e1c5"></a>

### `PROPERTY_HINT_GROUP_ENABLE`

Значение `42` · Перечисление `PropertyHint`

Указывает, что логическое свойство включит функцию, связанную с группой, в которой оно встречается. Свойство будет отображаться в виде флажка в заголовке группы. Работает только внутри группы или подгруппы.
По умолчанию отключение свойства скрывает все свойства в группе. Используйте необязательную строку подсказки `"checkbox_only"`, чтобы отключить это поведение.

<a id="entry-66cf94abbd2b08"></a>

### `PROPERTY_HINT_INPUT_NAME`

Значение `43` · Перечисление `PropertyHint`

Указывает, что свойство [String](type-String.md) или [StringName](type-StringName.md) является названием действия. Это позволяет выбрать любое название действия из списка действий в настройках проекта. Подсказка может содержать два варианта, разделённых запятой:
- Если они содержат `"show_builtin"`, в выборку включаются встроенные действия.
- Если они содержат `"loose_mode"`, включается свободный режим. Это позволяет выбрать название любого действия, даже если оно не представлено в списке действий.

<a id="entry-014f81398e5313"></a>

### `PROPERTY_HINT_FILE_PATH`

Значение `44` · Перечисление `PropertyHint`

Аналогично `PROPERTY_HINT_FILE`, но свойство хранится как необработанный путь, а не UID. Это означает, что ссылка будет повреждена при перемещении файла. По возможности используйте `PROPERTY_HINT_FILE`.

<a id="entry-34e2fc2bdec96f"></a>

### `PROPERTY_HINT_MAX`

Значение `45` · Перечисление `PropertyHint`

Представляет размер перечисления `PropertyHint`.

<a id="entry-ea4aea2d2a08ad"></a>

### `PROPERTY_USAGE_NONE`

Значение `0` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство не сохраняется и не отображается в редакторе. Это значение по умолчанию для неэкспортируемых свойств.

<a id="entry-bcd05c40bbbd68"></a>

### `PROPERTY_USAGE_STORAGE`

Значение `2` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство сериализуется и сохраняется в файле сцены (по умолчанию для экспортируемых свойств).

<a id="entry-9e32eaad8329b6"></a>

### `PROPERTY_USAGE_EDITOR`

Значение `4` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство отображается в [EditorInspector](type-EditorInspector.md) (по умолчанию для экспортированных свойств).

<a id="entry-358ffa19656edb"></a>

### `PROPERTY_USAGE_INTERNAL`

Значение `8` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство исключено из ссылки на класс.

<a id="entry-c778efd9d043b9"></a>

### `PROPERTY_USAGE_CHECKABLE`

Значение `16` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство можно проверить в [EditorInspector](type-EditorInspector.md).

<a id="entry-11c1140c6aa778"></a>

### `PROPERTY_USAGE_CHECKED`

Значение `32` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство проверяется в [EditorInspector](type-EditorInspector.md).

<a id="entry-b4867cd94078eb"></a>

### `PROPERTY_USAGE_GROUP`

Значение `64` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Используется для группировки свойств в редакторе. См. [EditorInspector](type-EditorInspector.md).

<a id="entry-57fc323363d85a"></a>

### `PROPERTY_USAGE_CATEGORY`

Значение `128` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Используется для категоризации свойств в редакторе.

<a id="entry-28cf27e0ee1c1e"></a>

### `PROPERTY_USAGE_SUBGROUP`

Значение `256` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Используется для группировки свойств в редакторе в подгруппу (в группе). См. [EditorInspector](type-EditorInspector.md).

<a id="entry-bd8207e2ed728e"></a>

### `PROPERTY_USAGE_CLASS_IS_BITFIELD`

Значение `512` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство является битовым полем, т.е. оно содержит несколько флагов, представленных в виде битов.

<a id="entry-7a2a34fe578175"></a>

### `PROPERTY_USAGE_NO_INSTANCE_STATE`

Значение `1024` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство не сохраняет свое состояние в [PackedScene](type-PackedScene.md).

<a id="entry-f5a0d4f5bb628d"></a>

### `PROPERTY_USAGE_RESTART_IF_CHANGED`

Значение `2048` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

При редактировании свойства пользователю предлагается перезапустить редактор.

<a id="entry-d7628470c6a109"></a>

### `PROPERTY_USAGE_SCRIPT_VARIABLE`

Значение `4096` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство является переменной скрипта. `PROPERTY_USAGE_SCRIPT_VARIABLE` может использоваться для различения экспортированных переменных скрипта от встроенных переменных (которые не имеют этого флага использования). По умолчанию `PROPERTY_USAGE_SCRIPT_VARIABLE` **не** применяется к переменным, которые создаются путем переопределения `Object._get_property_list` в скрипте.

<a id="entry-ee72d6fbf7f7e2"></a>

### `PROPERTY_USAGE_STORE_IF_NULL`

Значение `8192` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Значение свойства типа [Object](type-Object.md) будет сохранено, даже если его значение равно `null`.

<a id="entry-257440cbb8ab23"></a>

### `PROPERTY_USAGE_UPDATE_ALL_IF_MODIFIED`

Значение `16384` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Если это свойство изменено, все поля инспектора будут обновлены.

<a id="entry-3b1c22ae583e05"></a>

### `PROPERTY_USAGE_SCRIPT_DEFAULT_VALUE`

Значение `32768` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

**deprecated** Этот флаг не используется движком.

<a id="entry-afe14e8ad7b12d"></a>

### `PROPERTY_USAGE_CLASS_IS_ENUM`

Значение `65536` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство является переменной типа enum, т.е. оно принимает только именованные целочисленные константы из соответствующего перечисления.

<a id="entry-273e0c80c96fc7"></a>

### `PROPERTY_USAGE_NIL_IS_VARIANT`

Значение `131072` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Если свойство имеет значение по умолчанию `nil`, его тип будет [Variant](type-Variant.md).

<a id="entry-d17cf374117244"></a>

### `PROPERTY_USAGE_ARRAY`

Значение `262144` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Это свойство представляет собой количество элементов в массиве свойств, то есть в списке групп связанных свойств. Свойства, определенные с таким использованием, также должны иметь специальное поле `class_name` в формате `label,prefix`. Поле может также содержать дополнительные параметры, разделенные запятыми:
- `page_size=N`: Переопределяет `EditorSettings.interface/inspector/max_array_dictionary_items_per_page` для этого массива.
- `add_button_text=text`: Текст, отображаемый кнопкой «Добавить элемент».
- `static`: Элементы нельзя переставлять.
- `const`: Новые элементы нельзя добавлять.
- `numbered`: Рядом с каждым элементом будет отображаться индекс.
- `unfoldable`: Массив нельзя свернуть.
- `swap_method=method_name`: Метод, который будет вызываться при обмене местами двух элементов. Метод должен принимать 2 параметра типа [int](type-int.md), которые будут индексами обмениваемых элементов.
Обратите внимание, что создание полноценного массива свойств требует шаблонного кода, включающего `Object._get_property_list`.

<a id="entry-36c928f3837931"></a>

### `PROPERTY_USAGE_ALWAYS_DUPLICATE`

Значение `524288` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

При дублировании ресурса с помощью `Resource.duplicate` и установке этого флага для свойства этого ресурса свойство всегда должно дублироваться, независимо от параметра `subresources` bool.

<a id="entry-a4b179360839dd"></a>

### `PROPERTY_USAGE_NEVER_DUPLICATE`

Значение `1048576` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

При дублировании ресурса с помощью `Resource.duplicate` и установке этого флага для свойства этого ресурса свойство никогда не должно дублироваться, независимо от параметра `subresources` bool.

<a id="entry-e5bf7104be032f"></a>

### `PROPERTY_USAGE_HIGH_END_GFX`

Значение `2097152` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство отображается в редакторе только если поддерживаются современные методы отрисовки (метод отрисовки Совместимость исключен).

<a id="entry-ed18cf9763b0bf"></a>

### `PROPERTY_USAGE_NODE_PATH_FROM_SCENE_ROOT`

Значение `4194304` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство [NodePath](type-NodePath.md) всегда будет относительным к корню сцены. В основном полезно для локальных ресурсов.

<a id="entry-d42d29fba60114"></a>

### `PROPERTY_USAGE_RESOURCE_NOT_PERSISTENT`

Значение `8388608` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Используйте, когда ресурс создается «на лету», т. е. геттер всегда будет возвращать другой экземпляр. [ResourceSaver](type-ResourceSaver.md) нуждается в этой информации для правильного сохранения таких ресурсов.

<a id="entry-c0fc116dd69e6e"></a>

### `PROPERTY_USAGE_KEYING_INCREMENTS`

Значение `16777216` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Вставка ключевого кадра анимации этого свойства автоматически увеличит значение, что позволит легко создавать ключевые кадры для нескольких значений подряд.

<a id="entry-1e28eead7b1364"></a>

### `PROPERTY_USAGE_DEFERRED_SET_RESOURCE`

Значение `33554432` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

**deprecated** Этот флаг не используется движком.

<a id="entry-2f24afd0c7973e"></a>

### `PROPERTY_USAGE_EDITOR_INSTANTIATE_OBJECT`

Значение `67108864` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Если это свойство — [Resource](type-Resource.md), а базовый объект — [Node](type-Node.md), экземпляр ресурса будет автоматически создаваться всякий раз, когда узел создается в редакторе.

<a id="entry-a027ec64f821b0"></a>

### `PROPERTY_USAGE_EDITOR_BASIC_SETTING`

Значение `134217728` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство считается базовой настройкой и будет отображаться даже при отключенном расширенном режиме. Используется для настроек проекта.

<a id="entry-503d3e8d502a26"></a>

### `PROPERTY_USAGE_READ_ONLY`

Значение `268435456` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство доступно только для чтения в инспекторе редактора.

<a id="entry-ce423064ff9e40"></a>

### `PROPERTY_USAGE_SECRET`

Значение `536870912` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Свойство предустановки экспорта с этим флагом содержит конфиденциальную информацию и хранится отдельно от остальной конфигурации предустановки экспорта.

<a id="entry-2339e8c3837ea3"></a>

### `PROPERTY_USAGE_DEFAULT`

Значение `6` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Использование по умолчанию (хранение и редактор).

<a id="entry-d84a63dc3a0292"></a>

### `PROPERTY_USAGE_NO_EDITOR`

Значение `2` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Использование по умолчанию, но без отображения свойства в редакторе (хранение).

<a id="entry-30f9aa6b53c4d9"></a>

### `METHOD_FLAG_NORMAL`

Значение `1` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг для обычного метода.

<a id="entry-bb6bd907de5730"></a>

### `METHOD_FLAG_EDITOR`

Значение `2` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг для метода редактора.

<a id="entry-0df064702768c8"></a>

### `METHOD_FLAG_CONST`

Значение `4` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг для константного метода.

<a id="entry-4243afbdafd06d"></a>

### `METHOD_FLAG_VIRTUAL`

Значение `8` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг для виртуального метода.

<a id="entry-78dafa35405aad"></a>

### `METHOD_FLAG_VARARG`

Значение `16` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг для метода с переменным числом аргументов.

<a id="entry-722fa6affca786"></a>

### `METHOD_FLAG_STATIC`

Значение `32` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг для статического метода.

<a id="entry-b6fc5b4058ee24"></a>

### `METHOD_FLAG_OBJECT_CORE`

Значение `64` · Перечисление `MethodFlags` · Битовая маска `true`

Используется внутри. Позволяет не выгружать основные виртуальные методы (такие как `Object._notification`) в JSON API.

<a id="entry-9643cf5f0cb680"></a>

### `METHOD_FLAG_VIRTUAL_REQUIRED`

Значение `128` · Перечисление `MethodFlags` · Битовая маска `true`

Флаг обязательного виртуального метода. В GDScript этот флаг устанавливается для абстрактных функций.

<a id="entry-a558c125a2fd33"></a>

### `METHOD_FLAGS_DEFAULT`

Значение `1` · Перечисление `MethodFlags` · Битовая маска `true`

Флаги метода по умолчанию (нормальные).

<a id="entry-738b359f6998ea"></a>

### `UINT8_MAX`

Значение `255`

Максимальное значение 8-битного беззнакового целого числа.

<a id="entry-2d961b62176880"></a>

### `UINT16_MAX`

Значение `65535`

Максимальное значение 16-битного беззнакового целого числа.

<a id="entry-ebc25df5f1fc03"></a>

### `UINT32_MAX`

Значение `4294967295`

Максимальное значение 32-битного беззнакового целого числа.

<a id="entry-4f18e8c68ab9b9"></a>

### `INT8_MIN`

Значение `-128`

Минимальное значение 8-битного знакового целого числа.

<a id="entry-7a2fbe3275f289"></a>

### `INT8_MAX`

Значение `127`

Максимальное значение 8-битного знакового целого числа.

<a id="entry-3faf5c121b8064"></a>

### `INT16_MIN`

Значение `-32768`

Минимальное значение 16-битного знакового целого числа.

<a id="entry-b223333aced962"></a>

### `INT16_MAX`

Значение `32767`

Максимальное значение 16-битного знакового целого числа.

<a id="entry-839c6efbaeb036"></a>

### `INT32_MIN`

Значение `-2147483648`

Минимальное значение 32-битного знакового целого числа.

<a id="entry-76ab7bb7685be3"></a>

### `INT32_MAX`

Значение `2147483647`

Максимальное значение 32-битного знакового целого числа.

<a id="entry-5e62c83f364017"></a>

### `INT64_MIN`

Значение `-9223372036854775808`

Минимальное значение 64-битного знакового целого числа.

<a id="entry-d2760ec595d333"></a>

### `INT64_MAX`

Значение `9223372036854775807`

Максимальное значение 64-битного знакового целого числа.

<a id="entry-5c9a3e7a2007ef"></a>

### `TYPE_NIL`

Значение `0` · Перечисление `Variant.Type`

Переменная равна `null`.

<a id="entry-e711c0b1ae66a3"></a>

### `TYPE_BOOL`

Значение `1` · Перечисление `Variant.Type`

Переменная типа [bool](type-bool.md).

<a id="entry-4fec91c88d3f5f"></a>

### `TYPE_INT`

Значение `2` · Перечисление `Variant.Type`

Переменная типа [int](type-int.md).

<a id="entry-1150a31ebc30bd"></a>

### `TYPE_FLOAT`

Значение `3` · Перечисление `Variant.Type`

Переменная имеет тип [float](type-float.md).

<a id="entry-0a2d32afcde032"></a>

### `TYPE_STRING`

Значение `4` · Перечисление `Variant.Type`

Переменная типа [String](type-String.md).

<a id="entry-cf8dd58196e82d"></a>

### `TYPE_VECTOR2`

Значение `5` · Перечисление `Variant.Type`

Переменная типа [Vector2](type-Vector2.md).

<a id="entry-670ebc3b4b3d7b"></a>

### `TYPE_VECTOR2I`

Значение `6` · Перечисление `Variant.Type`

Переменная имеет тип [Vector2i](type-Vector2i.md).

<a id="entry-73d046cd98d866"></a>

### `TYPE_RECT2`

Значение `7` · Перечисление `Variant.Type`

Переменная типа [Rect2](type-Rect2.md).

<a id="entry-d5132d950e58e3"></a>

### `TYPE_RECT2I`

Значение `8` · Перечисление `Variant.Type`

Переменная имеет тип [Rect2i](type-Rect2i.md).

<a id="entry-d937b2bf7b91bc"></a>

### `TYPE_VECTOR3`

Значение `9` · Перечисление `Variant.Type`

Переменная типа [Vector3](type-Vector3.md).

<a id="entry-082ddad0a8458d"></a>

### `TYPE_VECTOR3I`

Значение `10` · Перечисление `Variant.Type`

Переменная имеет тип [Vector3i](type-Vector3i.md).

<a id="entry-d3cbd7f8d192ff"></a>

### `TYPE_TRANSFORM2D`

Значение `11` · Перечисление `Variant.Type`

Переменная типа [Transform2D](type-Transform2D.md).

<a id="entry-c1207397ac0ab4"></a>

### `TYPE_VECTOR4`

Значение `12` · Перечисление `Variant.Type`

Переменная имеет тип [Vector4](type-Vector4.md).

<a id="entry-5a0f3bc2fed263"></a>

### `TYPE_VECTOR4I`

Значение `13` · Перечисление `Variant.Type`

Переменная имеет тип [Vector4i](type-Vector4i.md).

<a id="entry-ae2498ba1e34cd"></a>

### `TYPE_PLANE`

Значение `14` · Перечисление `Variant.Type`

Переменная типа [Plane](type-Plane.md).

<a id="entry-d34f78dc471878"></a>

### `TYPE_QUATERNION`

Значение `15` · Перечисление `Variant.Type`

Переменная имеет тип [Quaternion](type-Quaternion.md).

<a id="entry-1207f30025d67d"></a>

### `TYPE_AABB`

Значение `16` · Перечисление `Variant.Type`

Переменная типа [AABB](type-AABB.md).

<a id="entry-0e46fab4e528d7"></a>

### `TYPE_BASIS`

Значение `17` · Перечисление `Variant.Type`

Переменная типа [Basis](type-Basis.md).

<a id="entry-69478e99fdf033"></a>

### `TYPE_TRANSFORM3D`

Значение `18` · Перечисление `Variant.Type`

Переменная имеет тип [Transform3D](type-Transform3D.md).

<a id="entry-33c777abd6caa7"></a>

### `TYPE_PROJECTION`

Значение `19` · Перечисление `Variant.Type`

Переменная имеет тип [Projection](type-Projection.md).

<a id="entry-d809cf422f6f43"></a>

### `TYPE_COLOR`

Значение `20` · Перечисление `Variant.Type`

Переменная типа [Color](type-Color.md).

<a id="entry-37ab41e96621a4"></a>

### `TYPE_STRING_NAME`

Значение `21` · Перечисление `Variant.Type`

Переменная имеет тип [StringName](type-StringName.md).

<a id="entry-52ee12feae0238"></a>

### `TYPE_NODE_PATH`

Значение `22` · Перечисление `Variant.Type`

Переменная типа [NodePath](type-NodePath.md).

<a id="entry-9f63755765350b"></a>

### `TYPE_RID`

Значение `23` · Перечисление `Variant.Type`

Переменная типа [RID](type-RID.md).

<a id="entry-bba333f016f590"></a>

### `TYPE_OBJECT`

Значение `24` · Перечисление `Variant.Type`

Переменная типа [Object](type-Object.md).

<a id="entry-1f1867b0beb4e6"></a>

### `TYPE_CALLABLE`

Значение `25` · Перечисление `Variant.Type`

Переменная имеет тип [Callable](type-Callable.md).

<a id="entry-1552a4e5433f9e"></a>

### `TYPE_SIGNAL`

Значение `26` · Перечисление `Variant.Type`

Переменная имеет тип [Signal](type-Signal.md).

<a id="entry-1464e9daf06608"></a>

### `TYPE_DICTIONARY`

Значение `27` · Перечисление `Variant.Type`

Переменная типа [Dictionary](type-Dictionary.md).

<a id="entry-f40556929e52c0"></a>

### `TYPE_ARRAY`

Значение `28` · Перечисление `Variant.Type`

Переменная типа [Array](type-Array.md).

<a id="entry-d27b6f4bb3de9e"></a>

### `TYPE_PACKED_BYTE_ARRAY`

Значение `29` · Перечисление `Variant.Type`

Переменная имеет тип [PackedByteArray](type-PackedByteArray.md).

<a id="entry-b5cee29106c3f4"></a>

### `TYPE_PACKED_INT32_ARRAY`

Значение `30` · Перечисление `Variant.Type`

Переменная имеет тип [PackedInt32Array](type-PackedInt32Array.md).

<a id="entry-c6a838f739cac3"></a>

### `TYPE_PACKED_INT64_ARRAY`

Значение `31` · Перечисление `Variant.Type`

Переменная имеет тип [PackedInt64Array](type-PackedInt64Array.md).

<a id="entry-cad54d43334727"></a>

### `TYPE_PACKED_FLOAT32_ARRAY`

Значение `32` · Перечисление `Variant.Type`

Переменная имеет тип [PackedFloat32Array](type-PackedFloat32Array.md).

<a id="entry-34bd381f8195e4"></a>

### `TYPE_PACKED_FLOAT64_ARRAY`

Значение `33` · Перечисление `Variant.Type`

Переменная имеет тип [PackedFloat64Array](type-PackedFloat64Array.md).

<a id="entry-665af7b44de23a"></a>

### `TYPE_PACKED_STRING_ARRAY`

Значение `34` · Перечисление `Variant.Type`

Переменная имеет тип [PackedStringArray](type-PackedStringArray.md).

<a id="entry-ec889531b52758"></a>

### `TYPE_PACKED_VECTOR2_ARRAY`

Значение `35` · Перечисление `Variant.Type`

Переменная имеет тип [PackedVector2Array](type-PackedVector2Array.md).

<a id="entry-f13adff5e92777"></a>

### `TYPE_PACKED_VECTOR3_ARRAY`

Значение `36` · Перечисление `Variant.Type`

Переменная имеет тип [PackedVector3Array](type-PackedVector3Array.md).

<a id="entry-0264cae5e07542"></a>

### `TYPE_PACKED_COLOR_ARRAY`

Значение `37` · Перечисление `Variant.Type`

Переменная имеет тип [PackedColorArray](type-PackedColorArray.md).

<a id="entry-85ce3f3038376e"></a>

### `TYPE_PACKED_VECTOR4_ARRAY`

Значение `38` · Перечисление `Variant.Type`

Переменная имеет тип [PackedVector4Array](type-PackedVector4Array.md).

<a id="entry-5ca9c4d5435dd7"></a>

### `TYPE_MAX`

Значение `39` · Перечисление `Variant.Type`

Представляет размер перечисления `Variant.Type`.

<a id="entry-e168f70df36da3"></a>

### `OP_EQUAL`

Значение `0` · Перечисление `Variant.Operator`

Оператор "Равно" (`==`).

<a id="entry-ce49fb7f73d5f0"></a>

### `OP_NOT_EQUAL`

Значение `1` · Перечисление `Variant.Operator`

Оператор "Не равно" (`!=`).

<a id="entry-c8fadd2b9c2a0e"></a>

### `OP_LESS`

Значение `2` · Перечисление `Variant.Operator`

Оператор "Меньше чем" (`<`).

<a id="entry-4c959839ff9f01"></a>

### `OP_LESS_EQUAL`

Значение `3` · Перечисление `Variant.Operator`

Оператор "Меньше чем или равно" (`<=`).

<a id="entry-e4d1904d491e93"></a>

### `OP_GREATER`

Значение `4` · Перечисление `Variant.Operator`

Оператор "Больше чем" (`>`).

<a id="entry-74ef551f11a4e5"></a>

### `OP_GREATER_EQUAL`

Значение `5` · Перечисление `Variant.Operator`

Оператор "Больше чем или равно" (`>=`).

<a id="entry-7e1fd6f647d040"></a>

### `OP_ADD`

Значение `6` · Перечисление `Variant.Operator`

Оператор сложения (`+`).

<a id="entry-63f7aa574dac44"></a>

### `OP_SUBTRACT`

Значение `7` · Перечисление `Variant.Operator`

Оператор вычитания (`-`).

<a id="entry-a0bcfcc2ae1820"></a>

### `OP_MULTIPLY`

Значение `8` · Перечисление `Variant.Operator`

Оператор умножения (`*`).

<a id="entry-b8ea6d7ffdc7ed"></a>

### `OP_DIVIDE`

Значение `9` · Перечисление `Variant.Operator`

Оператор деления (`/`).

<a id="entry-c25677342bcb46"></a>

### `OP_NEGATE`

Значение `10` · Перечисление `Variant.Operator`

Унарный оператор отрицания (`-`).

<a id="entry-dc291c7ce509db"></a>

### `OP_POSITIVE`

Значение `11` · Перечисление `Variant.Operator`

Унарный оператор "Плюс" (`+`).

<a id="entry-ac1965d9ccce6d"></a>

### `OP_MODULE`

Значение `12` · Перечисление `Variant.Operator`

Оператор остатка/модуля (`%`).

<a id="entry-e7bb46416b42de"></a>

### `OP_POWER`

Значение `13` · Перечисление `Variant.Operator`

Оператор power (`**`).

<a id="entry-cb7c8c2baa5a4c"></a>

### `OP_SHIFT_LEFT`

Значение `14` · Перечисление `Variant.Operator`

Оператор сдвига влево (`<<`).

<a id="entry-56f26e5a673422"></a>

### `OP_SHIFT_RIGHT`

Значение `15` · Перечисление `Variant.Operator`

Оператор сдвига вправо (`>>`).

<a id="entry-4834680babd1d4"></a>

### `OP_BIT_AND`

Значение `16` · Перечисление `Variant.Operator`

Побитовый оператор И (`&`).

<a id="entry-7a6f4763fa3e25"></a>

### `OP_BIT_OR`

Значение `17` · Перечисление `Variant.Operator`

Побитовый оператор ИЛИ (`|`).

<a id="entry-2e6fcb19ef9cb3"></a>

### `OP_BIT_XOR`

Значение `18` · Перечисление `Variant.Operator`

Побитовый оператор Исключающее ИЛИ (`^`).

<a id="entry-06614f53859214"></a>

### `OP_BIT_NEGATE`

Значение `19` · Перечисление `Variant.Operator`

Побитовый оператор НЕ (`~`).

<a id="entry-8ffc8b1bb699d8"></a>

### `OP_AND`

Значение `20` · Перечисление `Variant.Operator`

Оператор "Логическое И" (`and` или `&&`).

<a id="entry-a1940a01384a1b"></a>

### `OP_OR`

Значение `21` · Перечисление `Variant.Operator`

Логический оператор ИЛИ (`or` или `||`).

<a id="entry-3f49b87df0b23c"></a>

### `OP_XOR`

Значение `22` · Перечисление `Variant.Operator`

Логический оператор Исключающее ИЛИ (не реализован в GDScript).

<a id="entry-d371578a6294f3"></a>

### `OP_NOT`

Значение `23` · Перечисление `Variant.Operator`

Логический оператор НЕ (`not` или `!`).

<a id="entry-6a1e663f1a2edb"></a>

### `OP_IN`

Значение `24` · Перечисление `Variant.Operator`

Логический оператор В (`in`).

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `25` · Перечисление `Variant.Operator`

Представляет размер перечисления `Variant.Operator`.
