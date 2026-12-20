# RandomNumberGenerator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RandomNumberGenerator.xml)

Предоставляет методы генерации псевдослучайных чисел.

RandomNumberGenerator — это класс для генерации псевдослучайных чисел. В настоящее время он использует [PCG32](https://www.pcg-random.org/).
**Примечание:** Базовый алгоритм является деталью реализации и не должен зависеть от него.
Для генерации случайного числа с плавающей точкой (в заданном диапазоне) на основе зависящего от времени начального числа:


```
var rng = RandomNumberGenerator.new()
func _ready():
var my_random_number = rng.randf_range(-10.0, 10.0)
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Random number generation](../manual/tutorials/math/random_number_generation.html)

## Методы

<a id="entry-e47cd9510c3911"></a>

### `rand_weighted(weights: PackedFloat32Array) → int`

[random_number_generator.h, строка 59](../source/core/e4479c6a634d85.html#f10)

Returns a random integer between `0` and the size of the array that is passed as a parameter. Each value in the array should be a non-negative floating-point number that represents the relative likelihood that it will be returned as an index. A higher value means the value is more likely to be returned as an index, while a value of `0` means it will never be returned as an index.
For example, if `[0.5, 1, 1, 2]` is passed as a parameter, then the method is twice as likely to return `3` (the index of the value `2`) and twice as unlikely to return `0` (the index of the value `0.5`) compared to the indices `1` and `2`.
Prints an error and returns `-1` if the array is empty or contains any negative values.



```gdscript
var rng = RandomNumberGenerator.new()

var my_array = ["one", "two", "three", "four"]
var weights = PackedFloat32Array([0.5, 1, 1, 2])

# Prints one of the four elements in `my_array`.
# It is more likely to print "four", and less likely to print "one".
print(my_array[rng.rand_weighted(weights)])
```

<a id="entry-e09fcaf7633038"></a>

### `randf() → float`

[random_number_generator.h, строка 54](../source/core/e4479c6a634d85.html#f6)

Возвращает псевдослучайное число с плавающей точкой между `0.0` и `1.0` (включительно).

<a id="entry-bae181df69fc8b"></a>

### `randf_range(from: float, to: float) → float`

[random_number_generator.h, строка 55](../source/core/e4479c6a634d85.html#f7)

Возвращает псевдослучайное число с плавающей точкой между `from` и `to` (включительно).

<a id="entry-c2267550dff807"></a>

### `randfn(mean: float = 0.0, deviation: float = 1.0) → float`

[random_number_generator.h, строка 56](../source/core/e4479c6a634d85.html#f8)

Возвращает [нормально распределенное](https://en.wikipedia.org/wiki/Normal_distribution), псевдослучайное число с плавающей точкой из указанного `mean` и стандартного `deviation`. Это также известно как распределение Гаусса.
**Примечание:** Этот метод использует алгоритм [преобразование Box-Muller](https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform).

<a id="entry-2af34799a098cf"></a>

### `randi() → int`

[random_number_generator.h, строка 53](../source/core/e4479c6a634d85.html#f5)

Возвращает псевдослучайное 32-битное целое число без знака в диапазоне от `0` до `4294967295` (включительно).

<a id="entry-17b762d81a7e9b"></a>

### `randi_range(from: int, to: int) → int`

[random_number_generator.h, строка 57](../source/core/e4479c6a634d85.html#f9)

Возвращает псевдослучайное 32-битное целое число со знаком в диапазоне от `from` до `to` (включительно).

<a id="entry-5b02ea9bfcc276"></a>

### `randomize() → void`

[random_number_generator.h, строка 51](../source/core/e4479c6a634d85.html#f4)

Устанавливает основанное на времени начальное значение для этого экземпляра [RandomNumberGenerator](type-RandomNumberGenerator.md). В отличие от функций генерации случайных чисел [@GlobalScope](type-@GlobalScope.md), разные экземпляры [RandomNumberGenerator](type-RandomNumberGenerator.md) могут использовать разные начальные значения.

## Свойства

<a id="entry-94945ebf4bc802"></a>

### `seed`

Тип `int` · Запись `set_seed` · Чтение `get_seed` · По умолчанию `0`

Инициализирует состояние генератора случайных чисел на основе заданного начального значения. Заданное начальное значение даст воспроизводимую последовательность псевдослучайных чисел.
**Примечание:** Генератор случайных чисел (RNG) не имеет эффекта лавины и может выдавать похожие потоки случайных чисел при одинаковых начальных значениях. Рекомендуется использовать хеш-функцию для улучшения качества начальных значений, если они получены извне.
**Примечание:** Значение по умолчанию для этого свойства — псевдослучайное, и оно изменяется при вызове `randomize`. Значение `0`, указанное здесь, является заполнителем, а не фактическим начальным значением по умолчанию.
**Примечание:** Установка этого свойства приводит к побочному эффекту — изменению внутреннего `state`, поэтому убедитесь, что вы инициализировали начальное значение *перед* изменением `state`:


```
var rng = RandomNumberGenerator.new()
rng.seed = hash("Godot")
rng.state = 100 # Восстановить до ранее сохраненного состояния.
```

<a id="entry-2e9a9045acddd4"></a>

### `state`

Тип `int` · Запись `set_state` · Чтение `get_state` · По умолчанию `0`

Текущее состояние генератора случайных чисел. Сохраните и восстановите это свойство, чтобы восстановить генератор в предыдущее состояние:


```
var rng = RandomNumberGenerator.new()
print(rng.randf())
var saved_state = rng.state # Сохранить текущее состояние.
print(rng.randf()) # Продвинутое внутреннее состояние.
rng.state = saved_state # Восстановите состояние.
print(rng.randf()) # Печатает то же значение, что и ранее.
```


**Примечание:** Не устанавливайте state в произвольные значения, так как генератор случайных чисел требует, чтобы состояние имело определенные качества для правильного поведения. Его следует устанавливать только в значения, которые получены из самого свойства state. Чтобы инициализировать генератор случайных чисел с произвольным вводом, используйте вместо этого `seed`.
**Примечание:** Значение этого свойства по умолчанию — псевдослучайное и изменяется при вызове `randomize`. Значение `0`, задокументированное здесь, является заполнителем, а не фактическим состоянием по умолчанию.

## Дополнительные методы в дампе Windows

<a id="entry-efe7e8eddfba90"></a>

### `set_seed(seed: int) → void`

[random_number_generator.h, строка 45](../source/core/e4479c6a634d85.html#f0)

Записывает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32aff93e1394d8"></a>

### `get_seed() → int`

[random_number_generator.h, строка 46](../source/core/e4479c6a634d85.html#f1)

Возвращает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d55e312992994"></a>

### `set_state(state: int) → void`

[random_number_generator.h, строка 48](../source/core/e4479c6a634d85.html#f2)

Записывает значение свойства `state`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5a04336fa32d3a"></a>

### `get_state() → int`

[random_number_generator.h, строка 49](../source/core/e4479c6a634d85.html#f3)

Возвращает значение свойства `state`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/math/random_number_generator.cpp](../source/core/07266ed22057c7.html)
- [core/math/random_number_generator.h](../source/core/e4479c6a634d85.html)
