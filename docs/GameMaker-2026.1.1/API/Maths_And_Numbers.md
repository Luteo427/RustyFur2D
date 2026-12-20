# Maths And Numbers

[Алфавитный указатель](../Функции.md)

## abs

`abs(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает абсолютное значение аргумента ввода, так что если это положительное значение, то оно останется неизменным, но если отрицательное, то оно будет умножено на -1, чтобы сделать его положительным.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Число, которое можно повернуть абсолютно. |

Подсказка имён компилятора — `abs(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the absolute value of the input argument, so if it's a positive value then it will remain the same, but if it's negative it will be multiplied by -1 to make it positive.

`val` — The number to turn absolute.

</details>

**Особенности применения**

- Это добавит сумму, равную абсолютному значению разницы между нынешним положением x объекта и положением мыши x.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-df476d941352) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/abs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/abs.htm)

## angle_difference

`angle_difference(ang1, ang2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает наименьшее различие между двумя указанными углами, когда разница рассчитывается по отношению к углу источника в направлении угла назначения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ang1` | `Real` | Обязательный | 6.7.5.5 Угол назначения или мишени (в градусах) |
| `ang2` | `Real` | Обязательный | Угол отсчета (в градусах) |

Подсказка имён компилятора — `angle_difference(dest,src)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the smallest difference between the two specified angles, where the difference is calculated from the source angle towards the destination angle.

`ang1` — The destination or target angle (in degrees)

`ang2` — The source angle (in degrees)

</details>

**Особенности применения**

- Возвращение будет составлять от -180 до 180 градусов (при положительном углу против часовой стрелки и отрицательном угле по часовой стрелке).
- Взаимосвязь между углами "источник" и "настройка" настолько велика, что разница, которую вы получаете, назвав angle_difference(dest, src), когда вы добавляете значение src, дает вам дест-угл (хотя точные числа могут различаться).

[Карточка темы](../Темы/Maths_And_Numbers.md#p-208892ddcd49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/angle_difference.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/angle_difference.htm)

## arccos

`arccos(x)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное косинус (в радианах) x, в том случае, если cos(val)=n, arccos(n)=val, и полученное число будет от 0 до pi.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Угол (в радианах) для возвращения обратного косуса. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse cosine (in radians) of x, in that if cos(val)=n, arccos(n)=val, and the resulting number will be between 0 and pi.

`x` — The angle (in radians) to return the inverse cosine of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это будет принимать только число между -1 и 1 (что-то еще может вызвать ошибку).
- ПРИМЕЧАНИЕ Эта функция возвращает значение в радианах, а не градусах.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-5a6606caabec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arccos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arccos.htm)

## arcsin

`arcsin(x)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное синус (в радианах) x, в том смысле, что если sin(x)=n, дугсин(n)=x, и полученное число будет между pi/2 и pi/2.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Значение возврата обратного синуса. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse sine (in radians) of x, in that if sin(x)=n, arcsin(n)=x, and the resulting number will be between -pi/2 and pi/2.

`x` — The value to return the inverse sine of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это будет принимать значение только между -1 и 1 (что-либо еще может вызвать ошибку).
- ПРИМЕЧАНИЕ Эта функция возвращает значение в радианах, а не градусах.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-4e39737ff08e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arcsin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arcsin.htm)

## arctan

`arctan(x)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное касательное (в радианах) значение x.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Угол (в радианах) для возврата обратной касания. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse tangent (in radians) of x.

`x` — The angle (in radians) to return the inverse tangent of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвращает значение в радианах, а не градусах.
- Это будет принимать любое число, как, в отличие от загара, асимптоты арктаны находятся на оси y, что означает, что вам никогда не вернут число больше peri/2 или меньше pi/2.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-113df3f94161) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arctan.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arctan.htm)

## arctan2

`arctan2(y, x)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное касательное (в радианах) значение, полученное в виде соотношения y/x, где y = противоположная сторона треугольника и x = прилегающая сторона треугольника. В отличие от arctan(), функция arctan2() является действительной для всех углов и поэтому может использоваться для преобразования вектора в угол без риска деления на ноль, и она также возвращает результат в правильный квадрат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `y` | `Real` | Обязательный | Координаты y для расчета. |
| `x` | `Real` | Обязательный | Х координаты для расчета. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse tangent (in radians) of a value given as a ratio y/x, where y = opposite side of triangle and x = adjacent side of triangle. Unlike arctan(), the function arctan2() is valid for all angles and so may be used to convert a vector to an angle without risking division by zero, and it also returns a result in the correct quadrant.

`y` — The y coordinate to calculate.

`x` — The x coordinate to calculate.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Возвращение значения производится в радианах, а не градусах.
- В отличие от Арктана, функция arctan2(y, x) действительны для всех углов и поэтому может использоваться для преобразования вектора в угол без риска деления на ноль, и она также возвращает результат в правильный квадрант.
- Это будет устанавливать валь под правильным углом, в данном случае 0,79.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-69e5aa801dc6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arctan2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/arctan2.htm)

## ceil

`ceil(x)` → `Real`

**Статус** — Pure=`true`.

Эта функция принимает любое плавающее число и округляет его до ближайшего целого числа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Номер изменить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes any real number and rounds it up to the nearest integer.

`x` — The number to change.

</details>

**Особенности применения**

- При выполнении этой функции следует проявлять осторожность, поскольку одна из общих ошибок заключается в том, чтобы использовать ее для определения случайной величины и ожидать, что она всегда будет больше 1, т.е.
- Вы ожидаете, что этот код всегда будет давать целое число между 1 и 5, но это может быть не всегда так, поскольку существует очень малая вероятность того, что случайная функция возвратит 0, и округление 0 все еще дает 0.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-09aa00b7205b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/ceil.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/ceil.htm)

## choose

`choose(val1, ...)` → `ArgumentIdentity`

**Статус** — Pure=`true`.

Эта функция выбирает случайное значение из доводов, которые вы передаете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val1` | `ArgumentIdentity` | Обязательный | Входное значение, которое может быть струной, целым, переменным или постоянным. |
| `...` | `ArgumentIdentity` | Повторяемый | Входное значение, которое может быть струной, целым, переменным или постоянным. |

Подсказка имён компилятора — `choose(x1,x2,x3,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function chooses a random value from the arguments you pass it.

`val1` — An input value that can be string, integer, variable or constant.

`...` — An input value that can be string, integer, variable or constant.

</details>

**Особенности применения**

- Эта функция будет возвращать одно и то же значение каждый раз, когда игра запускается снова, потому что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения случайным в начале игры.
- Иногда вы хотите указать что-то, кроме чисел для случайного выбора, или числа, которые вы хотите, не в реальном порядке или в любом диапазоне.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-a1b4ed29ced8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/choose.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/choose.htm)

## clamp

`clamp(val, min, max)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно поддерживать входное значение между указанным диапазоном.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Значение для зажима. |
| `min` | `Real` | Обязательный | Минимальное значение для зажима между. |
| `max` | `Real` | Обязательный | Максимальное значение для зажима между. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can maintain an input value between a specified range.

`val` — The value to clamp.

`min` — The minimum value to clamp between.

`max` — The maximum value to clamp between.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c89346895f91) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/clamp.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/clamp.htm)

## cos

`cos(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает косинус угла в радианах. В правом треугольнике косинус определяется как cos(val) = прилегающая/гипотенуза, где валь является одним из трех углов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Угол (в радианах) для возвращения косинуса. |

Подсказка имён компилятора — `cos(radian_angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the cosine of an angle in radians. In a right-angled triangle the cosine is defined as cos(val) = adjacent / hypotenuse, where val is one of the three angles.

`val` — The angle (in radians) to return the cosine of.

</details>

**Особенности применения**

- Эта функция принимает значение радиана, а не градусов.
- Функция всегда возвращает число между -1 и 1.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-45dfd7f5a6bc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/cos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/cos.htm)

## darccos

`darccos(x)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратный косинус (в градусах) x, в том случае, если dcos(val)=n, darccos(n)=val, и полученное число будет от 0 до 180.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Значение возврата обратного косинуса. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse cosine (in degrees) of x, in that if dcos(val)=n, darccos(n)=val, and the resulting number will be between 0 and 180.

`x` — The value to return the inverse cosine of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это будет принимать только число между -1 и 1 (что-то еще может вызвать ошибку).
- ПРИМЕЧАНИЕ Эта функция возвращает значение в градусах, а не радиан.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-946cb97c5784) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darccos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darccos.htm)

## darcsin

`darcsin(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное синус (в градусах) x, в том случае, если dsin(x)=n, darcsin(n)=x, и полученное число будет от -90 до 90.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Значение возврата обратного синуса. |

Подсказка имён компилятора — `darcsin(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse sine (in degrees) of x, in that if dsin(x)=n, darcsin(n)=x, and the resulting number will be between -90 and 90.

`val` — The value to return the inverse sine of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это будет принимать только число между -1 и 1 (что-то еще может вызвать ошибку).
- ПРИМЕЧАНИЕ Эта функция возвращает значение в градусах, а не радиан.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-fb17ee76f930) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darcsin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darcsin.htm)

## darctan

`darctan(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное касательное (в градусах) х. Это будет принимать любое число, в отличие от dtan(), darctan() асимптоты находятся на оси у, так что это просто означает, что вы никогда не получите число больше 90 или меньше -90.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Значение для возврата обратной касания. |

Подсказка имён компилятора — `darctan(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse tangent (in degrees) of x. This will accept any number as, unlike dtan(), darctan() asymptotes are on the y axis so it just means you'll never get returned a number greater than 90 or less than -90.

`val` — The value to return the inverse tangent of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвращает значение в градусах, а не радиан.
- Это примет любое число, в отличие от Dtan, Darctan asymptotes на оси y, так что это просто значит, что вы никогда не получите больше 90 или меньше, чем -90.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-d63b9e439351) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darctan.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darctan.htm)

## darctan2

`darctan2(y, x)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает обратное касательное (в градусах) значение, полученное как y/x, где y = противолежащая сторона треугольника и x = прилегающая сторона треугольника. В отличие от darctan(), функция darctan2() является действительной для всех углов и поэтому может использоваться для преобразования вектора в угол без риска деления на ноль, и она также возвращает результат в правильный квадрант.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `y` | `Real` | Обязательный | Координаты y для расчета. |
| `x` | `Real` | Обязательный | Х координаты для расчета. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the inverse tangent (in degrees) of a value given as y/x, where y = Opposite side of triangle and x = Adjacent side of triangle. Unlike darctan(), the function darctan2() is valid for all angles and so may be used to convert a vector to an angle without risking division by zero, and it also returns a result in the correct quadrant.

`y` — The y coordinate to calculate.

`x` — The x coordinate to calculate.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Возвращение значения в градусах, а не радиан.
- В отличие от Darctan, функция Darctan2 действительны для всех углов и поэтому может быть использована для преобразования вектора в угол без риска деления на ноль, и она также возвращает результат в правильный квадрант.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-152f7aa18ca2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darctan2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/darctan2.htm)

## date_compare_date

`date_compare_date(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно проверить две даты, чтобы увидеть, какая из них будет раньше или позже другой. Функция возвращает -1 если дата 1 раньше, 0, если обе даты одинаковы, и 1, если дата 1 будет позже.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Дата, чтобы сравнить это с. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check two dates to see which one is the earlier or later than the other. The function returns -1 if date1 is earlier, 0 if both dates are the same, and 1 if date1 is later.

`date1` — The first date.

`date2` — The date to compare it to.

</details>

**Особенности применения**

- Это позволит установить значение "d" на соответствующую величину в зависимости от того, какая из дат является самой ранней, вероятно, 1, поскольку нынешняя дата будет более высокой, чем 15 сентября 2011 года.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-8543a0ccad8b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_compare_date.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_compare_date.htm)

## date_compare_datetime

`date_compare_datetime(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно проверить две даты и время, чтобы увидеть, какая из них раньше или позже, чем другая. Функция возвращает -1 если дата 1 раньше, 1 если дата1 позже и 0, если они одинаковые.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check two dates and times to see which one is the earlier or later than the other. The function returns -1 if date1 is earlier, 1 if date1 is later and 0 if they are the same.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это будет соответствовать значению d в зависимости от того, какая дата является самой ранней и вероятной, поскольку нынешняя дата будет более высокой, чем 15 сентября 2011 года.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-f15c7ee6817a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_compare_datetime.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_compare_datetime.htm)

## date_compare_time

`date_compare_time(datetime1, datetime2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно проверить две даты и время, чтобы увидеть, какая из них имеет компонент времени раньше или позже, чем другая. Функция возвращает -1 если время даты 1 раньше, 1 если время даты 1 позже и 0, если они одинаковые, и она игнорирует дату, так что буквально, какое время находится дальше в течение данного дня.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `datetime1` | `Real` | Обязательный | Первое свидание. |
| `datetime2` | `Real` | Обязательный | Время для сравнения первого с. |

Подсказка имён компилятора — `date_compare_time(date1,date2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check two dates and times to see which one has the time component earlier or later than the other. The function returns -1 if datetime1 is earlier, 1 if datetime1 is later and 0 if they are the same, and it ignores the date, so literally just which of the times is further through its given day.

`datetime1` — The first datetime.

`datetime2` — The datetime to compare the first one to.

</details>

**Особенности применения**

- Это позволит установить значение "d" в зависимости от того, какое из этих периодов времени является более ранним.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-79ce21998f90) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_compare_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_compare_time.htm)

## date_create_datetime

`date_create_datetime(year, month, day, hour, minute, second)` → `Real`

**Статус** — Pure=`true`.

Эта функция позволит получить значение времени на основе компонентов, приведенных в качестве аргументов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `year` | `Real` | Обязательный | Год, который надо наметить. |
| `month` | `Real` | Обязательный | Месяц, который надо назначить. |
| `day` | `Real` | Обязательный | День, который надо запустить. |
| `hour` | `Real` | Обязательный | Время на рассвет. |
| `minute` | `Real` | Обязательный | Минуту на старт. |
| `second` | `Real` | Обязательный | Вторая. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a datetime value from the components given as the arguments.

`year` — The year to set.

`month` — The month to set.

`day` — The day to set.

`hour` — The hour to set.

`minute` — The minute to set.

`second` — The second to set.

</details>

**Особенности применения**

- Это позволило бы установить "время времени" к указанной дате и времени и сохранить возвращенное значение в переменной "время времени времени времени".

[Карточка темы](../Темы/Maths_And_Numbers.md#p-ecf0b4958b6b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_create_datetime.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_create_datetime.htm)

## date_current_datetime

`date_current_datetime()` → `Real`

**Статус** — Pure=`true`.

Возвращает значение времени времени текущего момента. Время, которое возвращается, основано на часовой поясе по умолчанию для системы (т.е. местное время).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the date-time value of the current moment. The time returned is based on the default time zone for the system (i.e.: local time).

</details>

**Особенности применения**

- Это зафиксировало бы местные переменные время в час текущего времени, а мой день — в день текущего дня.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-2b3f502079ae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_current_datetime.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_current_datetime.htm)

## date_date_of

`date_date_of(date)` → `Real`

**Статус** — Pure=`true`.

Возвращает значение даты указанного времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для извлечения даты из. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the date value of the given datetime.

`date` — The datetime to extract the date from.

</details>

**Особенности применения**

- Это возвращает только текущую дату и хранит значение в переменной сегодня.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c524255bf215) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_date_of.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_date_of.htm)

## date_date_string

`date_date_string(date)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно создать строки, содержащие указанную дату, форматируя ее как день/месяц/год.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a string containing the given date, formatted as day/month/year.

`date` — The date to use.

</details>

**Особенности применения**

- Это позволит установить "str" для сохранения строки текущей даты и времени, как показано системой.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-42c7336d20ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_date_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_date_string.htm)

## date_datetime_string

`date_datetime_string(date)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно создать строку, содержащую время времени, которое вы записываете, для системы или устройства, которые запускают игру, когда она называется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a string containing the given datetime, formatted for the system or device that is running the game when the function is called.

`date` — The date to use.

</details>

**Особенности применения**

- Это будет означать "str" вроде "15 сентября 2011, 11:33.00" в зависимости от параметров системы для даты/время отображения и текущей даты и времени.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-869fd94dbed8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_datetime_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_datetime_string.htm)

## date_day_span

`date_day_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество дней между двумя датами. Это значение всегда положительное, и неполные дни будут возвращены как доля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of days between two dates. This value is always positive, and incomplete days will be returned as a fraction.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это позволит определить количество дней между 15 сентября 2011 года и 11.04.0 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-6d808e7b0552) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_day_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_day_span.htm)

## date_days_in_month

`date_days_in_month(date)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество дней, которое у данного месяца, 28, 29, 30 или 31.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of days that the given month has, either 28, 29, 30 or 31.

`date` — The date to use.

</details>

**Особенности применения**

- Это позволит установить число дней в текущем месяце.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-7000f173b162) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_days_in_month.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_days_in_month.htm)

## date_days_in_year

`date_days_in_year(date)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество дней, которое есть в данном году, возвращая 365 за обычный год и 366 за скачок за год.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of days that the given year has, returning 365 for a normal year, and 366 for a leap year.

`date` — The date to use.

</details>

**Особенности применения**

- Это позволит установить "дни" на количество дней в текущем году.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-a446b688eef2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_days_in_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_days_in_year.htm)

## date_get_day

`date_get_day(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает день (с 1 по 31) указанного времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the day (from 1 to 31) of the given datetime.

`date` — The date to check.

</details>

**Особенности применения**

- Это будет "мой день" до сегодняшнего дня.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-64b2cbb19dc0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_day.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_day.htm)

## date_get_day_of_year

`date_get_day_of_year(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает день (от 1 до 366) в течение года указанного времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the day (from 1 to 366) within the year of the given datetime.

`date` — The date to check.

</details>

**Особенности применения**

- Это будет означать, что мой день будет год до текущего дня года.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-9a216da279b2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_day_of_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_day_of_year.htm)

## date_get_hour

`date_get_hour(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает час указанного значения времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the hour of the given datetime value.

`date` — The datetime to check.

</details>

**Особенности применения**

- Это заставило бы меня поработать в это время.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-0469114f6541) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_hour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_hour.htm)

## date_get_hour_of_year

`date_get_hour_of_year(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает час указанного значения времени в течение года (от общего числа часов за год с учетом лет пик).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the hour of the given datetime value within the year (from the total number of hours for the year, taking into account leap years).

`date` — The datetime to check.

</details>

**Особенности применения**

- Это установило бы "мой час" до текущего часа года.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-19b7fc4df6e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_hour_of_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_hour_of_year.htm)

## date_get_minute

`date_get_minute(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает минуту указанного значения времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the minute of the given datetime value.

`date` — The datetime to check.

</details>

**Особенности применения**

- Это задаст "мою минуту" на текущую минуту.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-6b3055c6545a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_minute.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_minute.htm)

## date_get_minute_of_year

`date_get_minute_of_year(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает минуту указанного значения времени в течение года (от общего числа минут за год с учетом лет пик).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the minute of the given datetime value within the year (from the total number of minutes for the year, taking into account leap years).

`date` — The date to check.

</details>

**Особенности применения**

- Это будет означать, что мой мини-год будет в текущей минуте года.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c11e0fce1964) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_minute_of_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_minute_of_year.htm)

## date_get_month

`date_get_month(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает месяц указанного значения времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the month of the given datetime value.

`date` — The datetime to check.

</details>

**Особенности применения**

- Это будет означать, что мой месяц будет в текущем месяце.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-e31b8468c7a7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_month.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_month.htm)

## date_get_second

`date_get_second(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает вторую из указанного значения времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the second of the given datetime value.

`date` — The datetime to check.

</details>

**Особенности применения**

- Это будет второй раз по сей день.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-4cc28d8c64ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_second.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_second.htm)

## date_get_second_of_year

`date_get_second_of_year(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает вторую из указанного значения времени в течение года (от общего числа секунд за год с учетом лет пик).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the second of the given datetime value within the year (from the total number of seconds for the year, taking into account leap years).

`date` — The date to check.

</details>

**Особенности применения**

- Это будет означать, что "мой второй год" будет на текущий второй год года.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-a3bab3701f31) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_second_of_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_second_of_year.htm)

## date_get_timezone

`date_get_timezone()` → `Real`

**Статус** — Pure=`true`.

Эта функция получает базовый часовой пояс, используемый для всех остальных функций даты и времени, которые могут быть либо местными (как установлено системой), либо UTC.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the base time zone being used for all the rest of the date and time functions, which can be either local (as set by the system) or UTC.

</details>

**Особенности применения**

- Функция возвращает одну из следующих постоянных:
- Этот код проверяет настройку базового часового пояса для игры, и если это не UTC, то он его меняет.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-3cf525974adf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_timezone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_timezone.htm)

## date_get_week

`date_get_week(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает неделю указанного времени в течение года.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the week of the given datetime value within the year.

`date` — The datetime to check.

</details>

**Особенности применения**

- Это будет означать, что моя неделя будет на текущей неделе.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-8b08f154d5db) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_week.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_week.htm)

## date_get_weekday

`date_get_weekday(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение недели за день за время, указанное в дату. Это значение будет от 0 до 6.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Дата, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the week day value of the given datetime. This will be a value from 0 to 6.

`date` — The date to check.

</details>

**Особенности применения**

- Это задаст "мой день" до текущего будня.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-6737adb18959) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_weekday.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_weekday.htm)

## date_get_year

`date_get_year(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает год указанного времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время проверить дату. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the year of the given datetime.

`date` — The datetime to check.

</details>

**Особенности применения**

- Это будет означать "мой год" в текущем году.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-bc8411a07ddb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_get_year.htm)

## date_hour_span

`date_hour_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество часов между двумя датами. Это значение всегда положительное, и неполные часы будут возвращены в виде доли.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения первого с. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of hours between two dates. This value is always positive, and incomplete hours will be returned as a fraction.

`date1` — The first datetime.

`date2` — The datetime to compare the first one to.

</details>

**Особенности применения**

- Это позволит установить "дифф" на количество часов между 15 сентября 2011 года, 11:04.0 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-95209946443b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_hour_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_hour_span.htm)

## date_inc_day

`date_inc_day(date, amount)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно увеличить определенное значение времени на определенное количество дней, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для увеличения. |
| `amount` | `Real` | Обязательный | Количество дней (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of days, and it will return the new datetime value.

`date` — The datetime to add to.

`amount` — The number of days (must be an integer) to add.

</details>

**Особенности применения**

- Это заставило бы "мою новую дату" установить на текущую дату, но с добавлением 365 дней.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-40aae43efa14) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_day.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_day.htm)

## date_inc_hour

`date_inc_hour(date, amount)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно увеличить определенное значение времени на определенное количество часов, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для увеличения. |
| `amount` | `Real` | Обязательный | Количество часов (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of hours, and it will return the new datetime value.

`date` — The datetime to add to.

`amount` — The number of hours (must be an integer) to add.

</details>

**Особенности применения**

- Это зафиксирует мою новую дату до текущей, но с добавлением 24 часов.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-38c145f8c528) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_hour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_hour.htm)

## date_inc_minute

`date_inc_minute(date, amount)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно увеличить определенное значение времени на определенное количество минут, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для увеличения. |
| `amount` | `Real` | Обязательный | Количество минут (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of minutes, and it will return the new datetime value.

`date` — The datetime to add to.

`amount` — The number of minutes (must be an integer) to add.

</details>

**Особенности применения**

- Это зафиксирует "моё время для обновления" на текущую дату, но с добавлением 60 минут.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-18bcf6dd3f84) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_minute.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_minute.htm)

## date_inc_month

`date_inc_month(date, amount)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно увеличить определенное значение времени на определенное количество месяцев, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для увеличения. |
| `amount` | `Real` | Обязательный | Количество месяцев (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of months, and it will return the new datetime value.

`date` — The datetime to add to.

`amount` — The number of months (must be an integer) to add.

</details>

**Особенности применения**

- Это заложило бы "мою новую дату" на нынешнюю дату, но с добавлением 12 месяцев.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-b862990174b3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_month.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_month.htm)

## date_inc_second

`date_inc_second(date, amount)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно увеличить определенное значение времени на определенное количество секунд, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для увеличения. |
| `amount` | `Real` | Обязательный | Количество секунд (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of seconds, and it will return the new datetime value.

`date` — The datetime to add to.

`amount` — The number of seconds (must be an integer) to add.

</details>

**Особенности применения**

- Это задаст "моё время на новую дату" на текущую дату, но с добавлением 60 секунд.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-19b47428200d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_second.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_second.htm)

## date_inc_week

`date_inc_week(date, amount)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно увеличить определенное значение времени на определенное количество недель, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для увеличения. |
| `amount` | `Real` | Обязательный | Количество недель (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of weeks, and it will return the new datetime value.

`date` — The datetime to add to.

`amount` — The number of weeks (must be an integer) to add.

</details>

**Особенности применения**

- Это зафиксирует мою новую дату до текущей, но с добавлением 52 недель.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-069a5639e747) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_week.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_week.htm)

## date_inc_year

`date_inc_year(date, amount)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно увеличить определенное значение времени на определенное число лет, и оно возвратит новое значение времени времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для добавления |
| `amount` | `Real` | Обязательный | Количество лет (должно быть целым) для добавления. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can increment a given datetime value by a specific number of years, and it will return the new datetime value.

`date` — The datetime to add to

`amount` — The number of years (must be an integer) to add.

</details>

**Особенности применения**

- Это зафиксировало бы мою новую дату до нынешней, но с добавлением 1000 лет.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-fda796209e9d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_inc_year.htm)

## date_is_today

`date_is_today(date)` → `Bool`

**Статус** — Pure=`true`.

Данная функция возвращает true, если значение даты - это день, когда она проверяется (т.е. сегодня), или false в остальном. Это может быть полезной функцией для таких вещей, как Пасхальные Яйца в ваших играх, или для открытия сезонного контента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время, которое нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the given datetime value is the day it is being checked on (i.e.: today), or false otherwise. This can be a handy function for things like Easter Eggs in your games, or for unlocking seasonal content.

`date` — The datetime to use.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-748d440cdb52) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_is_today.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_is_today.htm)

## date_leap_year

`date_leap_year(date)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если годовой компонент данного значения времени будет скачком в год или false иначе. Это может быть удобной функцией для таких вещей, как Пасхальные Яйца в ваших играх, или для открытия специального контента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время, которое нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the year component of the given datetime value is a leap year or false otherwise. This can be a handy function for things like Easter Eggs in your games, or for unlocking special content.

`date` — The datetime to use.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-d109f09e7d27) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_leap_year.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_leap_year.htm)

## date_minute_span

`date_minute_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество минут между двумя датами. Это значение всегда положительное, и неполные минуты будут возвращены как доля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of minutes between two dates. This value is always positive, and incomplete minutes will be returned as a fraction.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это позволит установить количество минут между 15 сентября 2011 года, 11:04.0 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-94dee847bd92) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_minute_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_minute_span.htm)

## date_month_span

`date_month_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество месяцев между двумя датами. Это значение всегда положительное, и неполные месяцы будут возвращены как доля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of months between two dates. This value is always positive, and incomplete months will be returned as a fraction.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это позволит установить число месяцев между 15 сентября 2011 года и 11.04.0 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-2087396da26e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_month_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_month_span.htm)

## date_second_span

`date_second_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество секунд между двумя датами. Отчётное значение всегда положительное и будет целым числом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of seconds between two dates. The return value is always positive and will be a whole number.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это позволило бы установить число секунд между 15 сентября 2011 года, 11:04 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-18c438e48697) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_second_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_second_span.htm)

## date_set_timezone

`date_set_timezone(timezone)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает базовый часовой пояс для всех остальных функций, которые могут быть либо местными (как установлено системой), либо UTC.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `timezone` | `Real` | Обязательный | Время, которое нужно использовать для базового времени. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the base time zone to use for all the rest of the date and time functions, which can either be local (as set by the system) or UTC.

`timezone` — The time zone to use for the base time.

</details>

**Особенности применения**

- Для определения используемого времени (по умолчанию это местное время) вы используете одну из следующих констант:
- Этот код проверяет настройку базового часового пояса для игры, и если это не UTC, то он его меняет.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-16a300f0d391) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_set_timezone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_set_timezone.htm)

## date_time_of

`date_time_of(date)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение времени в заданное время.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время для извлечения времени из. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the time value of the given datetime.

`date` — The datetime to extract the time from.

</details>

**Особенности применения**

- Возвращение времени игнорирует "Дневной Спасатель времени" (и "Универсальный Время") и обычно используется в сочетании с другой функцией обработки времени/даты.
- Это позволит вернуть только текущее время и сохранить значение в переменной "время".

[Карточка темы](../Темы/Maths_And_Numbers.md#p-0451b4098054) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_time_of.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_time_of.htm)

## date_time_string

`date_time_string(date)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно создать строку, содержащую время, форматировать для системы или устройства, который запускает игру, когда она называется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date` | `Real` | Обязательный | Время, которое нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a string containing the given time, formatted for the system or device that is running the game when the function is called.

`date` — The datetime to use.

</details>

**Особенности применения**

- Это позволило бы установить указанную переменную на что-то вроде "11:36.00" в зависимости от параметров системы для времени/даты отображения и текущей даты и времени.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-e6c9ff605e65) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_time_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_time_string.htm)

## date_valid_datetime

`date_valid_datetime(year, month, day, hour, minute, second)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить значение даты, чтобы узнать, действительно ли оно (возвращение true) или нет (возвращение false). Заметьте, что эта функция будет считать действительный срок только после 1/1/1970 и что-либо до этого будет возвращено false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `year` | `Real` | Обязательный | Год, чтобы проверить. |
| `month` | `Real` | Обязательный | Месяц, чтобы проверить. |
| `day` | `Real` | Обязательный | День, чтобы проверить. |
| `hour` | `Real` | Обязательный | Час, чтобы проверить. |
| `minute` | `Real` | Обязательный | Минуту, чтобы проверить. |
| `second` | `Real` | Обязательный | Вторая проверка. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check a datetime value to see if it is valid (returns true) or not (returns false). Note that this function will only consider a valid datetime as being after 1/1/1970 and anything before that will return false.

`year` — The year to check.

`month` — The month to check.

`day` — The day to check.

`hour` — The hour to check.

`minute` — The minute to check.

`second` — The second to check.

</details>

**Особенности применения**

- Заметьте, что эта функция будет считать действительный срок только после 1/1/1970 и что-либо еще до этого возвратит false, так что чем раньше вы сможете проверить, тем раньше будет:
- Это определит дату моего вступления в должность на 15 сентября 2011 года, 10:03.30, если она является действительной величиной (которая является таковой).

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c88c1f2b1335) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_valid_datetime.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_valid_datetime.htm)

## date_week_span

`date_week_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество недель между двумя датами. Это значение всегда положительное, и неполные недели будут возвращены как доля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of weeks between two dates. This value is always positive, and incomplete weeks will be returned as a fraction.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это позволит установить "дифференцировать" количество недель между 15 сентября 2011 года, 11:04.0 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-91fd3c01f00f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_week_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_week_span.htm)

## date_year_span

`date_year_span(date1, date2)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить количество лет между двумя датами. Это значение всегда положительное, и неполные годы будут возвращены как доля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `date1` | `Real` | Обязательный | Первое свидание. |
| `date2` | `Real` | Обязательный | Время для сравнения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the number of years between two dates. This value is always positive, and incomplete years will be returned as a fraction.

`date1` — The first datetime.

`date2` — The datetime to compare it to.

</details>

**Особенности применения**

- Это позволит определить количество лет между 15 сентября 2011 годами, 11:04.0 и текущей датой и временем.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-f84d1b1ba4bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_year_span.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/date_year_span.htm)

## dcos

`dcos(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает косинус угла в градусах. В правом треугольнике косинус определяется как cos(val) = прилегающая/горипотенуза, где валь является одним из трех углов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Угол (в градусах) возврата косинуса. |

Подсказка имён компилятора — `dcos(degree_angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the cosine of an angle in degrees. In a right-angled triangle the cosine is defined as cos(val) = adjacent / hypotenuse, where val is one of the three angles.

`val` — The angle (in degrees) to return the cosine of.

</details>

**Особенности применения**

- Эта функция принимает значение в градусах, а не радиан.
- Функция всегда возвращает число между 1 и -1.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-f4fe2c7f0f93) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dcos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dcos.htm)

## degtorad

`degtorad(deg)` → `Real`

**Статус** — Pure=`true`.

Эта функция преобразует угол в градусах в угол в радианах. Эта функция преобразует градуса в радианы по формуле: angle_radians = angle_degrees * pi / 180;

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `deg` | `Real` | Обязательный | степени для преобразования. |

Подсказка имён компилятора — `degtorad(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function converts an angle in degrees to an angle in radians. This function translates degrees into radians using the formula: angle_radians = angle_degrees * pi / 180;

`deg` — The degrees to convert.

</details>

**Особенности применения**

- В ГМ все стандартные тригонометрические функции работают в радианах, но большинство людей работают в градусах, и это означает, что для преобразования ваших степеней в радианы вам нужно использовать эту функцию.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c98f4bc82c6a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/degtorad.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/degtorad.htm)

## distance_to_object

`distance_to_object(obj)` → `Real`

**Статус** — Pure=`true`.

Эта функция рассчитает расстояние от края ограничивающего ящика кнопки позывного объекта до ближайшего края ближайшего образца объекта указанного объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Id.Instance,Asset.GMObject` | Обязательный | Объект, на который нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function calculates the distance from the edge of the bounding box of the calling instance to the nearest edge of the nearest instance of the object specified.

`obj` — The object to check for.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если какой-либо из предметов не имеет спринтного изображения или маски, результаты будут неверными.
- Объект может быть индексом объекта или специальным идентификатором объекта, а также другим ключевым словом, и расстояние возвращается в пикселях.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-3bf9553a0fd0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/distance_to_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/distance_to_object.htm)

## distance_to_point

`distance_to_point(x, y)` → `Real`

**Статус** — Pure=`true`.

Эта функция рассчитает расстояние от края ограничивающего ящика примера вызова объекта до указанного положения (x, y) в комнате, при этом обратное значение должно быть в пикселях.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function calculates the distance from the edge of the bounding box of the calling instance to the specified (x , y) position in the room, with the return value being in pixels.

`x` — The x position to check.

`y` — The y position to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если объект вызова не имеет изображения спрайта или маски, результаты будут неверными.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-e4250750c779) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/distance_to_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/distance_to_point.htm)

## dot_product

`dot_product(x1, y1, x2, y2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает результат точки из двух 2D векторов, указанных как (x1, y1) и (x2, y2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого вектора. |
| `y1` | `Real` | Обязательный | Координаты y первого вектора. |
| `x2` | `Real` | Обязательный | Х координаты второго вектора. |
| `y2` | `Real` | Обязательный | Координаты y второго вектора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the dot product of two 2D vectors specified as (x1, y1) and (x2, y2).

`x1` — The x coordinate of the first vector.

`y1` — The y coordinate of the first vector.

`x2` — The x coordinate of the second vector.

`y2` — The y coordinate of the second vector.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Дополнительная информация содержится в разделе &amp;quot; Векторы &amp;quot; .
- Продукт точки — это значение, выражающее угловую взаимосвязь между двумя векторами, и он обнаруживается путем принятия двух векторов, умножения их вместе и добавления результатов.
- Фактически математическая формула может быть написана вот так:
- Таким образом, в 2D объемный продукт векторов a[x1,y1] и b[x2,y2] равен x1x2 + y1y2, что означает, что продукт точки в GameMaker рассчитывается следующим образом:

[Карточка темы](../Темы/Maths_And_Numbers.md#p-e360beb47f7b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product.htm)

## dot_product_3d

`dot_product_3d(x1, y1, z1, x2, y2, z2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает результат точки из двух трехмерных векторов, указанных как (x1, y1, z1) и (x2, y2, z2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого вектора. |
| `y1` | `Real` | Обязательный | Координаты y первого вектора. |
| `z1` | `Real` | Обязательный | Координаты z первого вектора. |
| `x2` | `Real` | Обязательный | Х координаты второго вектора. |
| `y2` | `Real` | Обязательный | Координаты y второго вектора. |
| `z2` | `Real` | Обязательный | Координаты z второго вектора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the dot product of two 3D vectors specified as (x1, y1, z1) and (x2, y2, z2).

`x1` — The x coordinate of the first vector.

`y1` — The y coordinate of the first vector.

`z1` — The z coordinate of the first vector.

`x2` — The x coordinate of the second vector.

`y2` — The y coordinate of the second vector.

`z2` — The z coordinate of the second vector.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Дополнительная информация содержится в разделе &amp;quot; Векторы &amp;quot; .
- Продукт точки — это значение, выражающее угловую взаимосвязь между двумя векторами, и он обнаруживается путем принятия двух векторов, умножения их вместе и добавления результатов.
- Фактически математическая формула может быть написана вот так:
- В 2D объемный продукт векторов a[x1,y1] и b[x2,y2] равен x1x2 + y1y2, так в 3D продукт точки векторов a[x1,y1,z1] и b[x1,y1,z1] равен x1x2 + y1y2 + z1z2.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-47173a9873c0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_3d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_3d.htm)

## dot_product_3d_normalised

`dot_product_3d_normalised(x1, y1, z1, x2, y2, z2)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает нормализованный продукт точки из двух трехмерных векторов, указанных как (x1, y1, z1) и (x2, y2, z2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого вектора. |
| `y1` | `Real` | Обязательный | Координаты y первого вектора. |
| `z1` | `Real` | Обязательный | Координаты z первого вектора. |
| `x2` | `Real` | Обязательный | Х координаты второго вектора. |
| `y2` | `Real` | Обязательный | Координаты y второго вектора. |
| `z2` | `Real` | Обязательный | Координаты z второго вектора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the normalised dot product of two 3D vectors, specified as (x1, y1, z1) and (x2, y2, z2).

`x1` — The x coordinate of the first vector.

`y1` — The y coordinate of the first vector.

`z1` — The z coordinate of the first vector.

`x2` — The x coordinate of the second vector.

`y2` — The y coordinate of the second vector.

`z2` — The z coordinate of the second vector.

</details>

**Особенности применения**

- Продукт точки — это значение, выражающее угловую взаимосвязь между двумя векторами, и он обнаруживается путем принятия двух векторов, умножения их вместе и добавления результатов.
- Фактически математическая формула может быть написана вот так:
- В 2D объемный продукт векторов a[x1,y1] и b[x2,y2] равен x1x2 + y1y2, так в 3D продукт точки векторов a[x1,y1,z1] и b[x1,y1,z1] равен x1x2 + y1y2 + z1z2.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-61fe20a852a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_3d_normalised.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_3d_normalised.htm)

## dot_product_3d_normalized

`dot_product_3d_normalized(x1, y1, z1, x2, y2, z2)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает нормализованный продукт точки из двух трехмерных векторов, указанных как (x1, y1, z1) и (x2, y2, z2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого вектора. |
| `y1` | `Real` | Обязательный | Координаты y первого вектора. |
| `z1` | `Real` | Обязательный | Координаты z первого вектора. |
| `x2` | `Real` | Обязательный | Х координаты второго вектора. |
| `y2` | `Real` | Обязательный | Координаты y второго вектора. |
| `z2` | `Real` | Обязательный | Координаты z второго вектора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the normalized dot product of two 3D vectors, specified as (x1, y1, z1) and (x2, y2, z2).

`x1` — The x coordinate of the first vector.

`y1` — The y coordinate of the first vector.

`z1` — The z coordinate of the first vector.

`x2` — The x coordinate of the second vector.

`y2` — The y coordinate of the second vector.

`z2` — The z coordinate of the second vector.

</details>

**Особенности применения**

- Продукт точки — это значение, выражающее угловую взаимосвязь между двумя векторами, и он обнаруживается путем принятия двух векторов, умножения их вместе и добавления результатов.
- Фактически математическая формула может быть написана вот так:
- В 2D объемный продукт векторов a[x1,y1] и b[x2,y2] равен x1x2 + y1y2, так в 3D продукт точки векторов a[x1,y1,z1] и b[x1,y1,z1] равен x1x2 + y1y2 + z1z2.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-61fe20a852a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_3d_normalised.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_3d_normalised.htm)

## dot_product_normalised

`dot_product_normalised(x1, y1, x2, y2)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает нормализованный продукт точки из двух 2D векторов, указанных как (x1, y1) и (x2, y2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого вектора. |
| `y1` | `Real` | Обязательный | Координаты y первого вектора. |
| `x2` | `Real` | Обязательный | Х координаты второго вектора. |
| `y2` | `Real` | Обязательный | Координаты y второго вектора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the normalised dot product of two 2D vectors specified as (x1, y1) and (x2, y2).

`x1` — The x coordinate of the first vector.

`y1` — The y coordinate of the first vector.

`x2` — The x coordinate of the second vector.

`y2` — The y coordinate of the second vector.

</details>

**Особенности применения**

- Продукт точки — это значение, выражающее угловую взаимосвязь между двумя векторами, и он обнаруживается путем принятия двух векторов, умножения их вместе и добавления результатов.
- Фактически математическая формула может быть написана вот так:
- Итак, в 2D продукт точки векторов a[x1,y1] и b[x2,2] равен x1x2 + y1y2, что означает, что dot_product в GameMaker рассчитывается следующим образом:

[Карточка темы](../Темы/Maths_And_Numbers.md#p-53e0dd2015b4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_normalised.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_normalised.htm)

## dot_product_normalized

`dot_product_normalized(x1, y1, x2, y2)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает нормализованный продукт точки из двух 2D векторов, указанных как (x1, y1) и (x2, y2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого вектора. |
| `y1` | `Real` | Обязательный | Координаты y первого вектора. |
| `x2` | `Real` | Обязательный | Х координаты второго вектора. |
| `y2` | `Real` | Обязательный | Координаты y второго вектора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the normalized dot product of two 2D vectors specified as (x1, y1) and (x2, y2).

`x1` — The x coordinate of the first vector.

`y1` — The y coordinate of the first vector.

`x2` — The x coordinate of the second vector.

`y2` — The y coordinate of the second vector.

</details>

**Особенности применения**

- Продукт точки — это значение, выражающее угловую взаимосвязь между двумя векторами, и он обнаруживается путем принятия двух векторов, умножения их вместе и добавления результатов.
- Фактически математическая формула может быть написана вот так:
- Итак, в 2D продукт точки векторов a[x1,y1] и b[x2,2] равен x1x2 + y1y2, что означает, что dot_product в GameMaker рассчитывается следующим образом:

[Карточка темы](../Темы/Maths_And_Numbers.md#p-53e0dd2015b4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_normalised.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dot_product_normalised.htm)

## dsin

`dsin(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает синус угла в градусах. В правом треугольнике синус определяется как синус (val) = противоположная/гипотенузе, где валь является одним из трех углов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Угол (в градусах) возврата синуса. |

Подсказка имён компилятора — `dsin(degree_angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the sine of an angle in degrees. In a right-angled triangle the sine is defined as sin(val) = opposite / hypotenuse, where val is one of the three angles.

`val` — The angle (in degrees) to return the sine of.

</details>

**Особенности применения**

- Эта функция принимает значение в градусах, а не радиан.
- Функция всегда возвращает число между -1 и 1.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-870f4de96d3e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dsin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dsin.htm)

## dtan

`dtan(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает касательную часть угла в градусах. В правом треугольнике тангенс определяется как загар (val) = противоположное/прилегающее к нему, где валь является одним из трех углов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Угол (в градусах) возврата касания. |

Подсказка имён компилятора — `dtan(degree_angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the tangent of an angle in degrees. In a right-angled triangle the tangent is defined as tan(val) = opposite / adjacent, where val is one of the three angles.

`val` — The angle (in degrees) to return the tangent of.

</details>

**Особенности применения**

- Эта функция принимает значение в градусах, а не радиан.
- ПРИМЕЧАНИЕ Большое число значений (например, 90 или -90) будет погрешнее с этой функцией из-за их возврата бесконечности, и графическое представление этого значения будет производить асимптоты на этих значениях.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-01308797d9bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dtan.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/dtan.htm)

## exp

`exp(n)` → `Real`

**Статус** — Pure=`true`.

Это функциональная мощность (e, n), где e приблизительно 2,718281828 (также известное как число Эйлера), и n - количество раз, которое оно должно умножаться.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Сила е. |

Подсказка имён компилятора — `exp(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This is the function power(e, n), where e is approximately 2.718281828 (also known as Euler's Number), and n is the number of times it should be multiplied by itself.

`n` — The power of e.

</details>

**Особенности применения**

- В основном это говорит: "Как много роста я получаю после n единиц времени (и 100% непрерывного роста)?"

[Карточка темы](../Темы/Maths_And_Numbers.md#p-629b9302ae2c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/exp.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/exp.htm)

## floor

`floor(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция принимает любое плавающее число и округляет его до ближайшего целого числа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Номера на пол. |

Подсказка имён компилятора — `floor(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes any real number and rounds it down to the nearest integer.

`n` — The number to floor.

</details>

**Особенности применения**

- Это похоже на круглую функцию, но она только падает, независимо от десятичной величины, поэтому пол (5.99999) возвратит 5, как и пол (5.2), пол (5.6457) и т.д.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-6f7c06f5f27f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/floor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/floor.htm)

## frac

`frac(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает часть n, то есть часть за десятичной точкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Номер изменить. |

Подсказка имён компилятора — `frac(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the fractional part of n, that is, the part behind the decimal dot.

`n` — The number to change.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-26ea8eaca236) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/frac.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/frac.htm)

## get_timer

`get_timer()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает время, когда ваша игра работает на выбранной платформе в микросекунды (в этой игре 1 млн микросекунд в секунду).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the time that your game has been running on the chosen platform in microseconds (there are 1 million microseconds per second).

</details>

**Особенности применения**

- Это позволит сохранить значение таймера в переменное время.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-04e2e66183c8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/get_timer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Date_And_Time/get_timer.htm)

## irandom

`irandom(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает случайное целое (общее число) значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Верхний диапазон, из которого будет выбран случайный номер. |

Подсказка имён компилятора — `irandom(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a random integer (whole number) value.

`n` — The upper range from which the random number will be selected.

</details>

**Особенности применения**

- Эта функция будет возвращать одно и то же значение каждый раз, когда игра запускается снова, потому что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения случайным в начале игры.
- Можно также использовать поплавки, но верхнее значение после точки будет исключено, поэтому irandom( 9.7) возвратит значение только с 0 до 9.
- Это даст один из десяти (с учетом 0 включено) шанс добавить 100 к счёту.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c9f05751f053) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/irandom.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/irandom.htm)

## irandom_range

`irandom_range(n1, n2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает случайное целое значение в данном диапазоне (оба включительно).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n1` | `Real` | Обязательный | Низкий конец диапазона, из которого будет выбран случайный номер. |
| `n2` | `Real` | Обязательный | Высокая точка диапазона, из которого будет выбран случайный номер. |

Подсказка имён компилятора — `irandom_range(x1,x2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a random integer value within the given range (both inclusive).

`n1` — The low end of the range from which the random number will be selected.

`n2` — The high end of the range from which the random number will be selected.

</details>

**Особенности применения**

- Эта функция будет возвращать одно и то же значение каждый раз, когда игра запускается снова, потому что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения случайным в начале игры.
- Функция аналогичена random_range() только с целыми значениями в качестве входа.
- Как и в случае функции irandom(), могут использоваться реальные числа, и в этом случае они округляются до ближайшего целого числа, например: irandom_range(6.2,9) дает значение между 6 и 9.
- Это позволит добавить к общему оценку от 500 до 600 (включительно).

[Карточка темы](../Темы/Maths_And_Numbers.md#p-91995a4fec61) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/irandom_range.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/irandom_range.htm)

## lengthdir_x

`lengthdir_x(len, dir)` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для получения x компонента положения "лен" пикселей от исходной точки и в направлении "дир".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `len` | `Real` | Обязательный | Длина пути к возвращению. |
| `dir` | `Real` | Обязательный | Направление точки возвращения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the x component of a position "len" pixels from the starting point and in direction "dir".

`len` — The length away of the point to return.

`dir` — The direction of the point to return.

</details>

**Особенности применения**

- Результаты в пределах +/-0,0001 целого числа округляются до этого целого.
- Если вы представляете круг вокруг объекта, а затем представляете точку где бы то ни было на этом круге, чтобы двигаться в эту точку мы должны переместить объект так много пикселей в этом направлении... так что эта функция (когда используется lengthdir_y) получает положение этой точки на окружности, которое будет использовано в коде объектом.
- Это создаст экземпляр объекта пули в (_xx, yy), который будет составлять 64 пикселя от исходного объекта в направлении угла изображения.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-6519b29b5a84) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/lengthdir_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/lengthdir_x.htm)

## lengthdir_y

`lengthdir_y(len, dir)` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для получения компонента y положения "лен" пикселей от исходной точки и в направлении "дир".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `len` | `Real` | Обязательный | Длина пути к возвращению. |
| `dir` | `Real` | Обязательный | Направление точки возвращения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the y component of a position "len" pixels from the starting point and in direction "dir".

`len` — The length away of the point to return.

`dir` — The direction of the point to return.

</details>

**Особенности применения**

- Результаты в пределах +/-0,0001 целого числа округляются до этого целого.
- Если вы представляете круг вокруг объекта, а затем представляете точку где бы то ни было на этом круге, чтобы двигаться в эту точку мы должны переместить объект так много пикселей в этом направлении... так что эта функция (когда используется lengthdir_x) получает положение этой точки на окружности, которое будет использовано в коде объектом.
- Это создаст экземпляр объекта пули в (_xx, yy), который будет составлять 64 пикселя от исходного объекта в направлении угла изображения.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-fb0a7502546e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/lengthdir_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/lengthdir_y.htm)

## lerp

`lerp(a, b, amt)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти значение, которое приравнивается к положению между двумя другими значениями для данного процентного показателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `a` | `Real` | Обязательный | Первое значение. |
| `b` | `Real` | Обязательный | Второе значение. |
| `amt` | `Real` | Обязательный | Сумма для интерполирования. |

Подсказка имён компилятора — `lerp(val1,val2,amount)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the value that equates to the position between two other values for a given percentage.

`a` — The first value.

`b` — The second value.

`amt` — The amount to interpolate.

</details>

**Особенности применения**

- вы получите обратный показатель 5, что составляет 50% от входного значения.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-065a45a35843) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/lerp.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/lerp.htm)

## ln

`ln(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает натуральный логарифм данного значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Входное значение. |

Подсказка имён компилятора — `ln(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the natural logarithm of the given value.

`n` — The input value.

</details>

**Особенности применения**

- Природный логарифм ln(n) — логарифм с основанием e (номер Euler).

[Карточка темы](../Темы/Maths_And_Numbers.md#p-bdb7f48af9ae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/ln.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/ln.htm)

## log10

`log10(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает логарифмовую основу 10 указанного числа, которое является числом 10's, которое нужно умножить вместе для получения n.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Входное значение. |

Подсказка имён компилятора — `log10(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the logarithm base 10 of the given number, which is the number of 10's that you need to multiply together to get n.

`n` — The input value.

</details>

**Особенности применения**

- Эта функция похожа на функцию log2, только если log10(n) получает число 10's, которое нам нужно умножить вместе, чтобы получить n.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-ace31226d1fd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/log10.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/log10.htm)

## log2

`log2(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает логарифмовую основу 2 данного числа, которое является числом 2's, которое нужно умножить вместе для получения n.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Входное значение. |

Подсказка имён компилятора — `log2(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the logarithm base 2 of the given number, which is the number of 2's that you need to multiply together to get n.

`n` — The input value.

</details>

**Особенности применения**

- Одним из общих примеров использования в программировании было бы расчет количества битов, которые необходимы для представления числа.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-3282398de704) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/log2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/log2.htm)

## logn

`logn(n, val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает логарифмическую основу n указанного числа, которое является числом раз, которые нужно умножить n для получения значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | База журнала. |
| `val` | `Real` | Обязательный | Входное значение. |

Подсказка имён компилятора — `logn(n,x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the logarithm base n of the given number, which is the number of times that you need to multiply n by itself to get the value.

`n` — The log base.

`val` — The input value.

</details>

**Особенности применения**

- Эта функция аналогична функциям log2 и log10, только вы указываете исходное значение log.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-384fadb8bade) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/logn.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/logn.htm)

## math_get_epsilon

`math_get_epsilon()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее значение эпсилон для целевой платформы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current epsilon value for the target platform.

</details>

**Особенности применения**

- Дополнительную информацию об эпсилоне см. в функции math_set_epsilon.
- Это позволит получить текущее значение эпсилон и сохранить его в местной переменной, которая затем проверяется и, если потребуется, новый эпсилон.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-f72198715656) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/math_get_epsilon.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/math_get_epsilon.htm)

## math_set_epsilon

`math_set_epsilon(epsilon)` → `Real`

**Статус** — Pure=`false`.

Эта функция устанавливает значение эпсилон для сопоставления числа, которое используется для определения того, достаточно ли близки два числа, подлежащие округлению, для того чтобы считаться "равными".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `epsilon` | `Real` | Обязательный | Новое значение эпсилон (от 0 до 0,999999999). |

Подсказка имён компилятора — `math_set_epsilon(new_epsilon)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the epsilon value for number comparisons, which is used to determine whether two numbers subject to rounding errors are close enough to be considered "equal".

`epsilon` — The new epsilon value (from 0 to 0.999999999).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Установление значения эпсилонной величины 0 отключит все округление, и использование значения 1 приведет к ошибке.
- Эпсилон используется для определения того, достаточно ли близко два числа, подлежащие округлению, чтобы считаться "равными".
- Это полезно при рассмотрении математики плавучих точек, поскольку оно может уменьшить «округляющие ошибки», которые делают определенные операции обратными значениями, которые представляются неверными или противоречащими тому, что мы ожидаем.
- Код не ведет себя так, как ожидалось, и возвращает false.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-bcc5bcb5774d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/math_set_epsilon.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/math_set_epsilon.htm)

## matrix_build

`matrix_build(x, y, z, xrotation, yrotation, zrotation, xscale, yscale, zscale, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`false`.

Эта функция создает матрицу преобразования на основе трехмерного (x, y, z) перевода, вращения и масштаба значений и возвращает его. Или факультативно пишет результат в существующую матрицу, которую вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | x компонент вектора перевода. |
| `y` | `Real` | Обязательный | y компонент вектора перевода. |
| `z` | `Real` | Обязательный | z компонент переводческого вектора. |
| `xrotation` | `Real` | Обязательный | Угол поворота вокруг оси х (в градусах). |
| `yrotation` | `Real` | Обязательный | Угол поворота вокруг оси y (в градусах). |
| `zrotation` | `Real` | Обязательный | Угол поворота вокруг оси z (в градусах). |
| `xscale` | `Real` | Обязательный | Размер x. |
| `yscale` | `Real` | Обязательный | Размеры y. |
| `zscale` | `Real` | Обязательный | Размер z. |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a custom transformation matrix from 3-dimensional (x, y, z) translation, rotation and scale values and returns it. Or optionally writes the result to an existing matrix that you specify.

`x` — The x component of the translation vector.

`y` — The y component of the translation vector.

`z` — The z component of the translation vector.

`xrotation` — The angle to rotate around the x-axis (in degrees °).

`yrotation` — The angle to rotate around the y-axis (in degrees °).

`zrotation` — The angle to rotate around the z-axis (in degrees °).

`xscale` — The x scale amount.

`yscale` — The y scale amount.

`zscale` — The z scale amount.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- В массиве, который хранит матрицу, содержится в общей сложности 16 значений, а элементы, хранящиеся в основном столбце, т.е. 4 первоначальных элемента являются колонкой 1, следующие 4 элемента являются колонкой 2 и так далее, в рамках матрицы 4х4.
- ПРИМЕЧАНИЕ, когда вы устанавливаете эту матрицу в программе GPU с использованием shader_set_uniform_f_array, shader_set_uniform_matrix или shader_set_uniform_matrix_array, в зависимости от типа программы GPU и целевой платформы, вы можете получить матрицу, перенесенную в программу GPU.
- ПРИМЕЧАНИЕ, когда вы строите матрицу таким образом, порядок работы - YXZ.
- ВАЖНЕЙШИЕ матрии, возвращаемые этой функцией, сначала применяют вращение, затем шкалу.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-e8adde213990) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build.htm)

## matrix_build_identity

`matrix_build_identity()` → `Array[Real]`

**Статус** — Pure=`true`.

Это создаст матрицу идентификации 4x4.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will build a 4x4 identity matrix.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-764b2ecaa97c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_identity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_identity.htm)

## matrix_build_lookat

`matrix_build_lookat(xfrom, yfrom, zfrom, xto, yto, zto, xup, yup, zup, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция создает матрицу "смотр-просмотр". И может факультативно записать результат в существующую матрицу, которую вы определите.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xfrom` | `Real` | Обязательный | Х координаты позиции, от которой можно смотреть. |
| `yfrom` | `Real` | Обязательный | Координаты y позиции, от которой можно смотреть. |
| `zfrom` | `Real` | Обязательный | z координаты позиции, от которой можно смотреть. |
| `xto` | `Real` | Обязательный | Х координаты позиции, на которую нужно смотреть. |
| `yto` | `Real` | Обязательный | Координаты y позиции, на которую нужно смотреть. |
| `zto` | `Real` | Обязательный | Координаты z позиции, на которую нужно смотреть. |
| `xup` | `Real` | Обязательный | Х координаты вектора "up". |
| `yup` | `Real` | Обязательный | Координаты y вектора "up". |
| `zup` | `Real` | Обязательный | Координаты z вектора "up". |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function builds a "look-at" (view) matrix. And can optionally write the result to an existing matrix that you specify.

`xfrom` — The x coordinate of the position to look from.

`yfrom` — The y coordinate of the position to look from.

`zfrom` — The z coordinate of the position to look from.

`xto` — The x coordinate of the position to look to.

`yto` — The y coordinate of the position to look to.

`zto` — The z coordinate of the position to look to.

`xup` — The x coordinate of the "up" vector.

`yup` — The y coordinate of the "up" vector.

`zup` — The z coordinate of the "up" vector.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- Поскольку эта функция изменяет матрицу просмотра, а не матрицу проекции, вы должны сначала инициализировать матрицу проекции с использованием другой матричной функции matrix_build_projection_perspective, затем использовать эту функцию для перемещения камеры обзора в пределах проекции.
- Для того чтобы установить вид, сначала нужно определить положение, которое вы видите, и которое указано параметрами (x, y, z).

[Карточка темы](../Темы/Maths_And_Numbers.md#p-b55248c5e2b4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_lookat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_lookat.htm)

## matrix_build_projection_ortho

`matrix_build_projection_ortho(w, h, znear, zfar, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция создает орфографическую проекцию, основанную на указанных параметрах (это стандартный метод проекции, используемый при создании комнаты в GameMaker без каких-либо изменений). И может факультативно записать результат в существующую матрицу, которую вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `w` | `Real` | Обязательный | Ширина проекции. |
| `h` | `Real` | Обязательный | Высота проекции. |
| `znear` | `Real` | Обязательный | Ближайший самолёт. |
| `zfar` | `Real` | Обязательный | Дальний самолёт. |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

Подсказка имён компилятора — `matrix_build_projection_ortho(width,height,znear,zfar,[result_matrix])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function builds an orthographic projection matrix based on the specified parameters (this is the default projection method used when you create a room in GameMaker without changing anything). And can optionally write the result to an existing matrix that you specify.

`w` — The width of the projection.

`h` — The height of the projection.

`znear` — The near clipping plane.

`zfar` — The far clipping plane.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- См.: Матрицу прогнозирования Y Flip (OpenGL)
- ПРИМЕЧАНИЕ Возможно, вам также потребуется временно отключить удаление скрытой поверхности, если вы хотите, чтобы информацию собрали независимо от текущего значения глубины.
- Иногда нужно перейти от перспективного проекции к орфографическому прогнозу, для чего и нужна эта функция.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-d478aa4b34e8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_projection_ortho.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_projection_ortho.htm)

## matrix_build_projection_perspective

`matrix_build_projection_perspective(width, height, znear, zfar, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция создает перспективную проекцию, основанную на размерах близкого к вырезке плоскости, используя определенные параметры. И может факультативно записать результат в существующую матрицу, которую вы определите.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `width` | `Real` | Обязательный | Ширина проекции в положении вблизи Z. |
| `height` | `Real` | Обязательный | Высота проекции в положении около Z. |
| `znear` | `Real` | Обязательный | Ближайший самолёт. |
| `zfar` | `Real` | Обязательный | Дальний самолёт. |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function builds a perspective projection matrix based on the dimensions of the near clipping plane, using the specified parameters. And can optionally write the result to an existing matrix that you specify.

`width` — The width of the projection at the near Z position.

`height` — The height of the projection at the near Z position.

`znear` — The near clipping plane.

`zfar` — The far clipping plane.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- См.: Матрицу прогнозирования Y Flip (OpenGL)
- Следует иметь в виду, что поле обзора камеры будет варьироваться в зависимости от указанной ширины, высоты и близкого к ним значения, поскольку ширина и высота проекции устанавливаются в положение Z, указанное в znear beystem.
- Например, при постоянном размере 640x480 поле обзора будет шире, если znear ближе к камере, но оно будет меньше, если znear будет далеко от камеры.
- В силу этого рекомендуется использовать znear - значение, идентичное ширине проекции, в результате чего поле обзора соответствует эквивалентной орфографической проекции.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-a57748873429) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_projection_perspective.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_projection_perspective.htm)

## matrix_build_projection_perspective_fov

`matrix_build_projection_perspective_fov(fov_y, aspect, znear, zfar, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция создает матрицу проекции перспектив на основе поля зрения с использованием указанных параметров. И может факультативно записать результат в существующую матрицу, которую вы определите.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fov_y` | `Real` | Обязательный | Вертикальный угол поля обзора. |
| `aspect` | `Real` | Обязательный | Соотношение между аспектами поля зрения. |
| `znear` | `Real` | Обязательный | Ближайший самолёт. |
| `zfar` | `Real` | Обязательный | Дальний самолёт. |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function builds a perspective projection matrix matrix based on field of view, using the specified parameters. And can optionally write the result to an existing matrix that you specify.

`fov_y` — The vertical angle of the field of view.

`aspect` — The aspect ratio of the field of view.

`znear` — The near clipping plane.

`zfar` — The far clipping plane.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- См.: Матрицу прогнозирования Y Flip (OpenGL)

[Карточка темы](../Темы/Maths_And_Numbers.md#p-476d0c05d101) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_projection_perspective_fov.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_build_projection_perspective_fov.htm)

## matrix_get

`matrix_get(type, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция получает текущую используемую матрицу данного типа, которая может быть либо мира, просмотра или проекции матрицы. И может факультативно записать результат в существующую матрицу, которую вы определите.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.MatrixType` | Обязательный | Тип матрицы для получения значений |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the currently used matrix of the given type, which can be either the world, view or projection matrix. And can optionally write the result to an existing matrix that you specify.

`type` — The type of matrix to get the values of

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- Матрица возвращается в виде 16 элементов, соответствующих данному типу матрицы 4x4, где колонка 1 хранится в элементах [0-3], колонка 2 хранится в элементах [4-7] и т.д. (см. изображения на главной странице).
- Имеющиеся матрицы - это обзор, проекция и мир, для которого вы используете одну из следующих констант:

[Карточка темы](../Темы/Maths_And_Numbers.md#p-56337d9bff4f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_get.htm)

## matrix_inverse

`matrix_inverse(matrix, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`false`.

Эта функция возвращает новую матрицу, которая является обратной матрицей, которую вы проходите, или факультативно пишет результат в существующую матрицу, которую вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `matrix` | `Array[Real]` | Обязательный | Матрица, чтобы получить обратное. |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a new matrix that is the inverse of the matrix you pass it, or optionally writes the result to an existing matrix that you specify.

`matrix` — The matrix to get the inverse of.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- Обратная матрица - это матрица, которая, умноженная на первоначальную матрицу, равна матрице идентичности.
- С более практической точки зрения, обратное изменение матрицы отменяет преобразование первоначальной матрицы.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-206f904f69f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_inverse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_inverse.htm)

## matrix_multiply

`matrix_multiply(matrix1, matrix2, [result_matrix])` → `Array[Real]`

**Статус** — Pure=`false`.

Эта функция умножает две матрицы, чтобы создать новую матрицу и возвращает результат в качестве новой матрицы, или факультативно пишет результат в существующую матрицу, которую вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `matrix1` | `Array[Real]` | Обязательный | Первый матричный индекс, который будет использоваться. |
| `matrix2` | `Array[Real]` | Обязательный | Второй матричный индекс, который будет использоваться. |
| `result_matrix` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти в матрице, в которой вы хотели бы сохранить результат. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function multiplies two matrices together to create a new matrix and returns the result as a new matrix, or optionally writes the result to an existing matrix that you specify.

`matrix1` — The first matrix index to use.

`matrix2` — The second matrix index to use.

`result_matrix` — Optionally you can pass in the matrix in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы не можете использовать матричную константу в качестве аргумента с этой функцией, так что если вы хотите умножить (например) матрицу просмотра с заказной матрицой, которую вы создали, вы должны сначала позвонить matrix_get и присвоить значения матрицы просмотра переменной массива, затем умножить ее на вашу запатентованную матрицу, а затем установить выбранную матрицу (вид, проекция или мир).
- Последовательность матриц умножения влияет на результат.
- Для того чтобы знать порядок, в котором применяются преобразования, содержащиеся в этих матрицах, их необходимо читать справа налево, т.е. в таблице результатов сначала применяется преобразование, хранящееся в матрице1, а затем преобразование, хранящееся в матрице2.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-5f7c3f698ec3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_multiply.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_multiply.htm)

## matrix_set

`matrix_set(type, matrix)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает текущую матрицу данного типа (мир, вид или проекция) для данной матрицы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.MatrixType` | Обязательный | Тип матрицы для получения значений |
| `matrix` | `Array[Real]` | Обязательный | Матрица данных как массив |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the current matrix of the given type (world, view or projection) to the given matrix.

`type` — The type of matrix to get the values of

`matrix` — The matrix data as an array

</details>

**Особенности применения**

- Имеющиеся типы матричных типов - это мир, вид и проекция, которые представлены следующими константами:
- Вы можете создать матрицу с использованием функций matrix_build* или просто создать массив самостоятельно и передать его в функцию.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-a4aa2f634c77) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_set.htm)

## matrix_stack_clear

`matrix_stack_clear()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция очищает матрицу.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function clears the matrix stack.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-5d9e316d2f75) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_clear.htm)

## matrix_stack_is_empty

`matrix_stack_is_empty()` → `Bool`

**Статус** — Pure=`true`.

Функция служит для проверки пустости матрицы (отходы true) или нет (отходы false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check whether the matrix stack is empty (returns true) or not (returns false).

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-05084fbcd11d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_is_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_is_empty.htm)

## matrix_stack_pop

`matrix_stack_pop()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет матрицу, которая находится на вершине текущего матрицового стопа.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes the matrix that is at the top of the current matrix stack.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-1630bcfe6889) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_pop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_pop.htm)

## matrix_stack_push

`matrix_stack_push(matrix)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция умножает указанную матрицу с матрицей, которая находится в верхнем ряду стопки матрицы, и нажимает полученную матрицу на стопку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `matrix` | `Array` | Обязательный | Матрица, чтобы подтолкнуть к стопке. |

Подсказка имён компилятора — `matrix_stack_push(...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function multiplies the given matrix with the matrix currently at the top of the matrix stack and pushes the resulting matrix onto the stack.

`matrix` — The matrix to push to the stack.

</details>

**Особенности применения**

- Максимум 50 единиц.
- Эта функция полезна для применения множественных матричных преобразуемых в ваши визуальные системы без необходимости вручную умножать различные матрицы вместе.
- Например, можно нажать на стопку базовую матрицу, которая рисует в определённой прямоугольной области (например, окно).

[Карточка темы](../Темы/Maths_And_Numbers.md#p-a9a3c0dfe164) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_push.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_push.htm)

## matrix_stack_set

`matrix_stack_set(matrix)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция перезаписывает текущий верх стопки матрицы с указанной матричной матрицей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `matrix` | `Array` | Обязательный | Матрица, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function overwrites the current top of the matrix stack with the specified matrix.

`matrix` — The matrix index to use.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-51f18464a2f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_set.htm)

## matrix_stack_top

`matrix_stack_top()` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает текущую верхнюю матрицу стопки, но не удаляет ее (для этого использования matrix_stack_pop()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current top matrix of the stack, but does not remove it (for that use matrix_stack_pop()).

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-69d9d398f360) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_top.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_stack_top.htm)

## matrix_transform_vertex

`matrix_transform_vertex(matrix, x, y, z, [w], [result_array])` → `Array[Real]`

**Статус** — Pure=`false`.

Эта функция преобразует вектор матричной и возвращает результат как новый массив, или факультативно пишет результат в существующий массив, который вы определяете. * selement[0] = x * selement[1] = y * selease[2] = z * selement[3] = w (если х, y, z и w представлены).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `matrix` | `Array[Real]` | Обязательный | Матрица, которую нужно использовать |
| `x` | `Real` | Обязательный | x компонент вектора преобразования |
| `y` | `Real` | Обязательный | y компонент вектора преобразования |
| `z` | `Real` | Обязательный | z компонент вектора преобразования |
| `w` | `Real` | Необязательный | W компонент вектора преобразования |
| `result_array` | `Array[Real]` | Необязательный | В факультативном порядке вы можете пройти через массив, в котором вы хотели бы, чтобы результат был сохранен. Это может обеспечить более высокую производительность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function transforms a vector by a matrix and returns the result as a new array, or optionally writes the result to an existing array that you specify. * array[0] = x * array[1] = y * array[2] = z * array[3] = w (if x, y, z and w are provided).

`matrix` — The matrix to use

`x` — The x component of the transform vector

`y` — The y component of the transform vector

`z` — The z component of the transform vector

`w` — The w component of the transform vector

`result_array` — Optionally you can pass in the array in which you would like the result to be stored. This can provide better performance.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При указании существующего массива размер всегда должен быть 4.
- Для преобразования требуется матрица преобразования (возвращаемая функцией matrix_build) и значения x, y и z вектора.
- Функция возвращает массив такого же размера, как и количество компонентов, которые вы предоставляете:

[Карточка темы](../Темы/Maths_And_Numbers.md#p-5ce9169f41ec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_transform_vertex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Matrix_Functions/matrix_transform_vertex.htm)

## max

`max(val0, ...)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает максимальное значение входа, которое может иметь столько, сколько вам потребуется (отметьте, что больше аргументов будет означать, что функция будет медленнее до parse).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val0` | `Real` | Обязательный | Первое значение для сравнения. |
| `...` | `Real` | Повторяемый | Нижеследующие значения. |

Подсказка имён компилятора — `max(x1,x2,x3,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the maximum of the input values, of which it can have as many as you require (note that more arguments will mean that the function will be slower to parse).

`val0` — The first value to compare.

`...` — The following values.

</details>

**Особенности применения**

- Это остановит игрока от выхода слева от комнаты.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-152dd672f6fe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/max.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/max.htm)

## mean

`mean(val0, ...)` → `Real`

**Статус** — Pure=`true`.

Эта функция работает, сводя воедино все входные значения и деля их по своему номеру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val0` | `Real` | Обязательный | Первое значение, которое будет использоваться при расчете. |
| `...` | `Real` | Повторяемый | Нижеследующие значения. |

Подсказка имён компилятора — `mean(x1,x2,x3,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function works by adding up all the input values and then dividing them by their own number.

`val0` — The first value to use in computation.

`...` — The following values.

</details>

**Особенности применения**

- Вы можете иметь столько аргументов, сколько вам потребуется (отметьте, что больше аргументов будет означать, что функция будет медленнее, чем parse).
- Это позволит установить координаты x и y со средними координатами трех игроков, obj_player1, obj_player2 и obj_player3.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-73f62edcd2d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/mean.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/mean.htm)

## median

`median(val0, ...)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает медиану исходных значений, т.е. среднее значение или больше двух средних значений, когда число аргументов равно числу.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val0` | `Real` | Обязательный | Первое значение, которое будет использоваться при расчете. |
| `...` | `Real` | Повторяемый | Нижеследующие значения. |

Подсказка имён компилятора — `median(x1,x2,x3,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the median of the input values, that is, the middle value, or the larger of the two middle values when the number of arguments is even.

`val0` — The first value to use in computation.

`...` — The following values.

</details>

**Особенности применения**

- В функции может быть столько аргументов, сколько потребуется (отметим, что больше аргументов будет означать, что функция будет медленнее до петля), что все должно быть реальными значениями.
- Это остановит игрока от выхода из комнаты с помощью медианы в качестве зажима.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-c5a4f59f1f68) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/median.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/median.htm)

## min

`min(val0, ...)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает минимальное значение входа, которое может иметь столько, сколько вам потребуется (отметьте, что больше аргументов будет означать, что функция будет медленнее до parse).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val0` | `Real` | Обязательный | Первое значение для сравнения. |
| `...` | `Real` | Повторяемый | Нижеследующие значения. |

Подсказка имён компилятора — `min(x1,x2,x3,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the minimum of the input values, of which it can have as many as you require (note that more arguments will mean that the function will be slower to parse).

`val0` — The first value to compare.

`...` — The following values.

</details>

**Особенности применения**

- Это остановит игрока выйти справа от комнаты.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-2d34dee062f4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/min.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/min.htm)

## point_direction

`point_direction(x1, y1, x2, y2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает направление вектора, сформированного указанными компонентами (x1, y1) и (x2, y2) по отношению к фиксированным координатам x/y помещения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х первого компонента вектора |
| `y1` | `Real` | Обязательный | Координаты y первого компонента вектора |
| `x2` | `Real` | Обязательный | Координаты х второго компонента вектора |
| `y2` | `Real` | Обязательный | Координаты y второго компонента вектора |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the direction of a vector formed by the specified components (x1, y1) and (x2, y2) in relation to the fixed x/y coordinates of the room.

`x1` — The x coordinate of the first component of the vector

`y1` — The y coordinate of the first component of the vector

`x2` — The x coordinate of the second component of the vector

`y2` — The y coordinate of the second component of the vector

</details>

**Особенности применения**

- Например, на рисунке ниже, если мы хотим получить направление от позиции игрока корабля к позиции врага, чтобы мы могли выстрелить ракетой против врага, то мы используем эту функцию (точный код находится в примере ниже изображения):

[Карточка темы](../Темы/Maths_And_Numbers.md#p-fb987835aa08) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/point_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/point_direction.htm)

## point_distance

`point_distance(x1, y1, x2, y2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает длину вектора, сформированного указанными компонентами (x1, y1) и (x2, y2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х первого компонента вектора |
| `y1` | `Real` | Обязательный | Координаты y первого компонента вектора |
| `x2` | `Real` | Обязательный | Координаты х второго компонента вектора |
| `y2` | `Real` | Обязательный | Координаты y второго компонента вектора |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the length of a vector formed by the specified components (x1, y1) and (x2, y2).

`x1` — The x coordinate of the first component of the vector

`y1` — The y coordinate of the first component of the vector

`x2` — The x coordinate of the second component of the vector

`y2` — The y coordinate of the second component of the vector

</details>

**Особенности применения**

- Например, на рисунке ниже, если мы хотим получить расстояние между положением корабля игрока и позициями врага, чтобы мы могли рассчитать, достаточно ли близко противник, чтобы стрелять в то время мы использовали бы эту функцию (точный код находится в примере ниже изображения):

[Карточка темы](../Темы/Maths_And_Numbers.md#p-14dcb6fafc9b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/point_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/point_distance.htm)

## point_distance_3d

`point_distance_3d(x1, y1, z1, x2, y2, z2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает длину вектора, сформированного указанными компонентами (x1, y1, z1) и (x2, y2, z2).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х первого компонента вектора |
| `y1` | `Real` | Обязательный | Координаты y первого компонента вектора |
| `z1` | `Real` | Обязательный | Координаты z первого компонента вектора |
| `x2` | `Real` | Обязательный | Координаты х второго компонента вектора |
| `y2` | `Real` | Обязательный | Координаты y второго компонента вектора |
| `z2` | `Real` | Обязательный | Координаты z второго компонента вектора |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the length of a vector formed by the specified components (x1, y1, z1) and (x2, y2, z2).

`x1` — The x coordinate of the first component of the vector

`y1` — The y coordinate of the first component of the vector

`z1` — The z coordinate of the first component of the vector

`x2` — The x coordinate of the second component of the vector

`y2` — The y coordinate of the second component of the vector

`z2` — The z coordinate of the second component of the vector

</details>

**Особенности применения**

- Функция работает точно так же, как point_distance_3d, но с добавлением факторинга в значение z (глубина) для использования в 3D пространстве.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-ab4adde7f135) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/point_distance_3d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/point_distance_3d.htm)

## power

`power(x, n)` → `Real`

**Статус** — Pure=`true`.

Это возвращает значение числа, умноженного на "n" число раз.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Номер изменить. |
| `n` | `Real` | Обязательный | Сколько раз умножить х самостоятельно. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will return the value of a number multiplied by itself "n" number of times.

`x` — The number to change.

`n` — How many times to multiply x by itself.

</details>

**Особенности применения**

- Это добавит значение, которое держит переменная "dmg" к мощности 3 к переменной баллов.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-5dde34b515e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/power.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/power.htm)

## radtodeg

`radtodeg(rad)` → `Real`

**Статус** — Pure=`true`.

Эта функция преобразует угол в радианах в угол в градусах. Функция преобразует радиан в градусы с использованием формулы: угол_градус = угол_радиан * 180 / pi;

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `rad` | `Real` | Обязательный | Радианы, чтобы обратить. |

Подсказка имён компилятора — `radtodeg(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function converts an angle in radians to an angle in degrees. The function translates radians into degrees using the formula: angle_degrees = angle_radians * 180 / pi;

`rad` — The radians to convert.

</details>

**Особенности применения**

- После того как вы делаете свои расчеты, используя грех, потому что и т.д., результат в радианах.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-6a2170230eb8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/radtodeg.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/radtodeg.htm)

## random

`random(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает случайное число (десиональное) плавающей точки между 0,0 (включающее) и указанным верхним пределом (включающим).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Верхний диапазон, из которого будет выбран случайный номер. |

Подсказка имён компилятора — `random(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a random floating-point (decimal) number between 0.0 (inclusive) and the specified upper limit (inclusive).

`n` — The upper range from which the random number will be selected.

</details>

**Особенности применения**

- Эта функция будет возвращать одно и то же значение каждый раз, когда игра запускается снова, потому что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения случайным в начале игры.
- Например, случайный (100) возвратит значение от 0 до 100,00, но это значение может быть 22.56473!
- Это даст примерно один из десяти шансов на увеличение счёта на 100.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-68b7b559f454) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random.htm)

## random_get_seed

`random_get_seed()` → `Real`

**Статус** — Pure=`true`.

Эта функция позволяет получить семя, использованное в GameMaker для создания случайных чисел.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function retrieves the seed used by GameMaker to generate random numbers.

</details>

**Особенности применения**

- Для создания случайного числа GameMaker начинается с случайного числа семян.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-782b1419f686) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random_get_seed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random_get_seed.htm)

## random_range

`random_range(n1, n2)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает случайное число (десантное) плавающей точки между указанным нижним пределом (включающим) и указанным верхним пределом (включающим).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n1` | `Real` | Обязательный | Низкий конец диапазона, из которого будет выбран случайный номер. |
| `n2` | `Real` | Обязательный | Высокая точка диапазона, из которого будет выбран случайный номер. |

Подсказка имён компилятора — `random_range(x1,x2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a random floating-point (decimal) number between the specified lower limit (inclusive) and the specified upper limit (inclusive).

`n1` — The low end of the range from which the random number will be selected.

`n2` — The high end of the range from which the random number will be selected.

</details>

**Особенности применения**

- Эта функция будет возвращать одно и то же значение каждый раз, когда игра запускается снова, потому что GameMaker генерирует один и тот же первоначальный случайный семечко каждый раз, чтобы сделать отладочный код гораздо легче. Чтобы избежать использования этого поведения случайным в начале игры.
- Например, random_range(20,50) возвращает случайное число с 20.00 до 50.00, но значение может быть таким же, как 38.65265.
- Это добавит к общему очко в любой точке от 500 до 600.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-f35c50bfdb9a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random_range.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random_range.htm)

## random_set_seed

`random_set_seed(val, [fixRangeBug])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет семя, используемое на GameMaker для получения случайных чисел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Семя, которое нужно сесть. |
| `fixRangeBug` | `Bool` | Необязательный | Если параметр указан (не имеет значения на значение), то для инициализации случайного состояния используется другой алгоритм, что позволит избежать ошибки, ограничивающей эффективный диапазон случайного состояния. |

Подсказка имён компилятора — `random_set_seed(seed, [fixRangeBug])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the seed used by GameMaker to generate random numbers.

`val` — The seed to set.

`fixRangeBug` — if parameter is given (does not matter on the value) it will use a different algorithm to initialise the random state, avoiding a bug that limited the effective range of the random state.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, хотя это семенное вещество даст последовательные результаты по каждой целевой платформе, результаты могут варьироваться в зависимости от платформы в силу того, каким образом работает каждая целевая платформа.
- Для создания случайного числа GameMaker начинается с случайного числа семян.
- Вы можете указать любое значение в факультативном втором аргументе fix_range_bug, который использует альтернативную функцию для установки семян, что должно обеспечить более высокий диапазон случайного состояния.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-543ea25ea7ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random_set_seed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/random_set_seed.htm)

## randomise

`randomise()` → `Real`

**Статус** — британское написание, Pure=`false`.

Эта функция устанавливает семя на случайное значение. Если вам нужно сохранить последовательное значение в ряде прогонов игры, то вместо этого вы должны использовать random_set_seed().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the seed to a random value. Should you need to keep a consistent value over a number of runs of a game, however, you should be using random_set_seed() instead.

</details>

**Особенности применения**

- Если вам нужно сохранить последовательное значение для нескольких прогонов игры, то вместо этого вы должны использовать random_set_seed.
- Просьба иметь в виду, что при использовании функции случайного числа в GameMaker году начальный семенной материал всегда является одинаковым, поскольку это облегчает отслеживание ошибок и отладку.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-fd7490330708) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/randomise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/randomise.htm)

## randomize

`randomize()` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция устанавливает семя на случайное значение. Если вам нужно сохранить последовательное значение в ряде прогонов игры, вы должны использовать random_set_seed().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the seed to a random value. Should you need to keep a consistent value over a number of runs of a game, you should be using random_set_seed().

</details>

**Особенности применения**

- Если вам нужно сохранить последовательное значение для нескольких прогонов игры, то вместо этого вы должны использовать random_set_seed.
- Просьба иметь в виду, что при использовании функции случайного числа в GameMaker году начальный семенной материал всегда является одинаковым, поскольку это облегчает отслеживание ошибок и отладку.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-fd7490330708) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/randomise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/randomise.htm)

## round

`round(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция принимает число плавающей точки и округляет его до ближайшего целого числа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Номера на круг. |

Подсказка имён компилятора — `round(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes a real number and rounds it up or down to the nearest integer.

`n` — The number to round.

</details>

**Особенности применения**

- В особом случае, когда поставляемое число является точно полуинтенсивным (1,5, 17.5 -2,5 и т.д.), это число округляется до ближайшего четного значения, например 2,5 округляется до 2, а 3,5 округляется до 4.
- Это означает, что если доля значения равна 0,5, то округленный результат является четным целым, ближайшим к входному значению.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-92f405004644) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/round.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/round.htm)

## sign

`sign(n)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает число плюс, отрицательный или нет и возвращает 1-1, 0, соответственно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Номер, чтобы получить знак. |

Подсказка имён компилятора — `sign(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a number is positive, negative or neither and returns 1, -1, 0 respectively.

`n` — The number to get the sign of.

</details>

**Особенности применения**

- Например, знак (458) возвратит 1, знак (5) возвратит -1, а знак (0) возвратит 0.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-18230ba2604e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/sign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/sign.htm)

## sin

`sin(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает синус угла в радианах. В правом треугольнике синус определяется как синус(val) = противоположная/гипотенузе, где валь является одним из трех углов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Угол (в радианах) возврата синуса. |

Подсказка имён компилятора — `sin(radian_angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the sine of an angle in radians. In a right-angled triangle the sine is defined as sin(val) = opposite / hypotenuse, where val is one of the three angles.

`val` — The angle (in radians) to return the sine of.

</details>

**Особенности применения**

- Эта функция принимает значение радиана, а не градусов.
- Функция всегда возвращает число между -1 и 1.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-4041a5d9dff7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/sin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/sin.htm)

## sqr

`sqr(val)` → `Real`

**Статус** — Pure=`true`.

Умножает число само по себе и возвращает квадрат этого числа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Номер на квадрат. |

Подсказка имён компилятора — `sqr(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Multiplies a number by itself and so returns the square of that number.

`val` — The number to square.

</details>

[Карточка темы](../Темы/Maths_And_Numbers.md#p-dd41ee032e3f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/sqr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/sqr.htm)

## sqrt

`sqrt(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает квадратный корень указанного числа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Номер, чтобы получить квадратный корень. |

Подсказка имён компилятора — `sqrt(x)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the square root of the given number.

`val` — The number to get the square root of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Отрицательные значения, превышающие или равные отрицательному эпсилону, зажимаются до 0, т.е. они считаются 0 См. math_set_epsilon.
- Если вы умножаете число самим собой, вы получаете квадрат этого числа, но иногда вы хотите сделать обратное и получить квадратный корень числа.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-ee8d774a4495) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/sqrt.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Number_Functions/sqrt.htm)

## tan

`tan(val)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает касательную часть угла в радианах. В правом треугольнике тангенс определяется как загар (val) = противоположное/прилегающее к нему, где валь является одним из трех углов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Угол (в радианах) для возврата касания. |

Подсказка имён компилятора — `tan(radian_angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the tangent of an angle in radians. In a right-angled triangle the tangent is defined as tan(val) = opposite / adjacent, where val is one of the three angles.

`val` — The angle (in radians) to return the tangent of.

</details>

**Особенности применения**

- Эта функция принимает значение радиана, а не градусов.
- ПРИМЕЧАНИЕ pi/2, (3*pi/2), -pi/2 и большое число других значений будут погрешны с этой функцией из-за их возврата бесконечности, графическое представление этого будет производить асимптоты на этих значениях.

[Карточка темы](../Темы/Maths_And_Numbers.md#p-b69b0dd86860) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/tan.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Maths_And_Numbers/Angles_And_Distance/tan.htm)
