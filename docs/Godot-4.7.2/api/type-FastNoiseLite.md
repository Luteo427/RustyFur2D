# FastNoiseLite

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Noise](type-Noise.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/noise/doc_classes/FastNoiseLite.xml)

Генерирует шум с помощью библиотеки FastNoiseLite.

Этот класс генерирует шум с помощью библиотеки FastNoiseLite, которая представляет собой набор из нескольких алгоритмов шума, включая Cellular, Perlin, Value и другие.
Большинство генерируемых значений шума находятся в диапазоне `[-1, 1]`, но не всегда. Некоторые алгоритмы клеточного шума возвращают результаты выше `1`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-b11b914d477135"></a>

### `cellular_distance_function`

Тип `int` · Запись `set_cellular_distance_function` · Чтение `get_cellular_distance_function` · Перечисление `FastNoiseLite.CellularDistanceFunction` · По умолчанию `0`

Определяет, как вычисляется расстояние до ближайшей/второй по близости точки.

<a id="entry-98b4d04f366c2b"></a>

### `cellular_jitter`

Тип `float` · Запись `set_cellular_jitter` · Чтение `get_cellular_jitter` · По умолчанию `1.0`

Максимальное расстояние, на которое точка может сместиться от своей позиции сетки. Установите `0` для равномерной сетки.

<a id="entry-3ec4ed0a56b433"></a>

### `cellular_return_type`

Тип `int` · Запись `set_cellular_return_type` · Чтение `get_cellular_return_type` · Перечисление `FastNoiseLite.CellularReturnType` · По умолчанию `1`

Тип возврата из расчетов клеточного шума.

<a id="entry-b27a5a1801e152"></a>

### `domain_warp_amplitude`

Тип `float` · Запись `set_domain_warp_amplitude` · Чтение `get_domain_warp_amplitude` · По умолчанию `30.0`

Устанавливает максимальное расстояние деформации от начала координат.

<a id="entry-3993c3a8c9aa4a"></a>

### `domain_warp_enabled`

Тип `bool` · Запись `set_domain_warp_enabled` · Чтение `is_domain_warp_enabled` · По умолчанию `false`

Если этот параметр включен, для деформации пространства используется другой экземпляр FastNoiseLite, что приводит к искажению шума.

<a id="entry-73d8152ef4e792"></a>

### `domain_warp_fractal_gain`

Тип `float` · Запись `set_domain_warp_fractal_gain` · Чтение `get_domain_warp_fractal_gain` · По умолчанию `0.5`

Определяет силу каждого последующего слоя шума, который используется для деформации пространства.
Низкое значение делает больший акцент на базовых слоях с более низкой частотой, тогда как высокое значение делает больший акцент на слоях с более высокой частотой.

<a id="entry-736f293b7298a7"></a>

### `domain_warp_fractal_lacunarity`

Тип `float` · Запись `set_domain_warp_fractal_lacunarity` · Чтение `get_domain_warp_fractal_lacunarity` · По умолчанию `6.0`

Изменение частоты между октавами, также известное как «лакунарность», фрактального шума, искажающего пространство. Увеличение этого значения приводит к повышению октав, создавая шум с более мелкими деталями и более грубым внешним видом.

<a id="entry-e2d5a9bdeb6cfe"></a>

### `domain_warp_fractal_octaves`

Тип `int` · Запись `set_domain_warp_fractal_octaves` · Чтение `get_domain_warp_fractal_octaves` · По умолчанию `5`

Количество слоев шума, которые выбираются для получения окончательного значения фрактального шума, искажающего пространство.

<a id="entry-30f6cbed9957c2"></a>

### `domain_warp_fractal_type`

Тип `int` · Запись `set_domain_warp_fractal_type` · Чтение `get_domain_warp_fractal_type` · Перечисление `FastNoiseLite.DomainWarpFractalType` · По умолчанию `1`

Метод объединения октав во фрактал, используемый для деформации пространства.

<a id="entry-fb5a8d1781eac8"></a>

### `domain_warp_frequency`

Тип `float` · Запись `set_domain_warp_frequency` · Чтение `get_domain_warp_frequency` · По умолчанию `0.05`

Частота шума, который деформирует пространство. Низкая частота приводит к плавному шуму, а высокая частота приводит к более грубому, гранулярному шуму.

<a id="entry-af61b5c7810288"></a>

### `domain_warp_type`

Тип `int` · Запись `set_domain_warp_type` · Чтение `get_domain_warp_type` · Перечисление `FastNoiseLite.DomainWarpType` · По умолчанию `0`

Алгоритм варпа.

<a id="entry-fcdc9e85896da8"></a>

### `fractal_gain`

Тип `float` · Запись `set_fractal_gain` · Чтение `get_fractal_gain` · По умолчанию `0.5`

Определяет силу каждого последующего слоя шума во фрактальном шуме.
Низкое значение делает больший акцент на базовых слоях с более низкой частотой, тогда как высокое значение делает больший акцент на слоях с более высокой частотой.

<a id="entry-392958a6eb080d"></a>

### `fractal_lacunarity`

Тип `float` · Запись `set_fractal_lacunarity` · Чтение `get_fractal_lacunarity` · По умолчанию `2.0`

Множитель частоты между последующими октавами. Увеличение этого значения приводит к тому, что более высокие октавы производят шум с более тонкими деталями и более грубым внешним видом.

<a id="entry-dd5908f34567de"></a>

### `fractal_octaves`

Тип `int` · Запись `set_fractal_octaves` · Чтение `get_fractal_octaves` · По умолчанию `5`

Количество слоев шума, которые выбираются для получения окончательного значения для типов фрактального шума.

<a id="entry-5196e618e41f05"></a>

### `fractal_ping_pong_strength`

Тип `float` · Запись `set_fractal_ping_pong_strength` · Чтение `get_fractal_ping_pong_strength` · По умолчанию `2.0`

Устанавливает силу фрактального типа пинг-понга.

<a id="entry-8381dbdcb9bb94"></a>

### `fractal_type`

Тип `int` · Запись `set_fractal_type` · Чтение `get_fractal_type` · Перечисление `FastNoiseLite.FractalType` · По умолчанию `1`

Метод объединения октав во фрактал.

<a id="entry-bfbd437638f1c8"></a>

### `fractal_weighted_strength`

Тип `float` · Запись `set_fractal_weighted_strength` · Чтение `get_fractal_weighted_strength` · По умолчанию `0.0`

Более высокий вес означает, что более высокие октавы оказывают меньшее влияние, если более низкие октавы оказывают большее влияние.

<a id="entry-f735bdaf2fb463"></a>

### `frequency`

Тип `float` · Запись `set_frequency` · Чтение `get_frequency` · По умолчанию `0.01`

Частота для всех типов шума. Низкая частота приводит к гладкому шуму, а высокая частота приводит к более грубому, более гранулярному шуму.

<a id="entry-e523019b90eaff"></a>

### `noise_type`

Тип `int` · Запись `set_noise_type` · Чтение `get_noise_type` · Перечисление `FastNoiseLite.NoiseType` · По умолчанию `1`

Используемый алгоритм шума.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector3` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector3(0, 0, 0)`

Перевести входные координаты шума по заданному [Vector3](type-Vector3.md).

<a id="entry-94945ebf4bc802"></a>

### `seed`

Тип `int` · Запись `set_seed` · Чтение `get_seed` · По умолчанию `0`

Начальное значение случайного числа для всех типов шума.

## Константы и перечисления

<a id="entry-78038d768bb407"></a>

### `TYPE_VALUE`

Значение `5` · Перечисление `NoiseType`

Решетке точек присваиваются случайные значения, а затем они интерполируются на основе соседних значений.

<a id="entry-885c50f5a285b7"></a>

### `TYPE_VALUE_CUBIC`

Значение `4` · Перечисление `NoiseType`

Аналогично шуму значений (`TYPE_VALUE`), но медленнее. Имеет большую дисперсию пиков и впадин.
Кубический шум можно использовать для предотвращения определённых артефактов при использовании шума значений для создания рельефной карты. В целом, этот режим следует всегда использовать, если шум значений используется для карты высот или рельефной карты.

<a id="entry-2c70cd46f6ea42"></a>

### `TYPE_PERLIN`

Значение `3` · Перечисление `NoiseType`

Решетка случайных градиентов. Их скалярные произведения интерполируются для получения значений между решетками.

<a id="entry-9cee1d52c19a8a"></a>

### `TYPE_CELLULAR`

Значение `2` · Перечисление `NoiseType`

Сотовая связь включает в себя как шум Worley, так и диаграммы Voronoi, которые создают различные области с одинаковым значением.

<a id="entry-aabe1beb87ccbc"></a>

### `TYPE_SIMPLEX`

Значение `0` · Перечисление `NoiseType`

В отличие от `TYPE_PERLIN`, градиенты существуют в симплексной решетке, а не в сетке сетки, избегая направленных артефактов. Внутренне использует тип шума OpenSimplex2 от FastNoiseLite.

<a id="entry-da79c61c599138"></a>

### `TYPE_SIMPLEX_SMOOTH`

Значение `1` · Перечисление `NoiseType`

Измененная, более качественная версия `TYPE_SIMPLEX`, но медленнее. Внутренне использует тип шума OpenSimplex2S от FastNoiseLite.

<a id="entry-fc00aaff9a4180"></a>

### `FRACTAL_NONE`

Значение `0` · Перечисление `FractalType`

Отсутствие фрактального шума.

<a id="entry-bba8d13c2fd91b"></a>

### `FRACTAL_FBM`

Значение `1` · Перечисление `FractalType`

Метод, использующий дробное броуновское движение для объединения октав во фрактал.

<a id="entry-c13ae9123bcef7"></a>

### `FRACTAL_RIDGED`

Значение `2` · Перечисление `FractalType`

Метод объединения октав во фрактал, в результате чего получается «ребристый» вид.

<a id="entry-2ab7ea8a1f35d4"></a>

### `FRACTAL_PING_PONG`

Значение `3` · Перечисление `FractalType`

Метод объединения октав во фрактал с эффектом пинг-понга.

<a id="entry-7d39007e4a52a4"></a>

### `DISTANCE_EUCLIDEAN`

Значение `0` · Перечисление `CellularDistanceFunction`

Евклидово расстояние до ближайшей точки.

<a id="entry-62e43a1eb29794"></a>

### `DISTANCE_EUCLIDEAN_SQUARED`

Значение `1` · Перечисление `CellularDistanceFunction`

Квадрат Евклидова расстояния до ближайшей точки.

<a id="entry-58678fc5607142"></a>

### `DISTANCE_MANHATTAN`

Значение `2` · Перечисление `CellularDistanceFunction`

Расстояние по Манхэттену (по шкале taxicab) до ближайшей точки.

<a id="entry-dc52b94b0cbaa2"></a>

### `DISTANCE_HYBRID`

Значение `3` · Перечисление `CellularDistanceFunction`

Сочетание `DISTANCE_EUCLIDEAN` и `DISTANCE_MANHATTAN` для получения изогнутых границ ячеек.

<a id="entry-481c004384bb78"></a>

### `RETURN_CELL_VALUE`

Значение `0` · Перечисление `CellularReturnType`

Функция расстояния между ячейками вернет одинаковое значение для всех точек внутри ячейки.

<a id="entry-14efca92779df3"></a>

### `RETURN_DISTANCE`

Значение `1` · Перечисление `CellularReturnType`

Функция расстояния по ячейке вернет значение, определяемое расстоянием до ближайшей точки.

<a id="entry-65614741b31662"></a>

### `RETURN_DISTANCE2`

Значение `2` · Перечисление `CellularReturnType`

Функция расстояния по ячейке возвращает расстояние до второй ближайшей точки.

<a id="entry-cf9dc1efad54b2"></a>

### `RETURN_DISTANCE2_ADD`

Значение `3` · Перечисление `CellularReturnType`

Расстояние до ближайшей точки прибавляется к расстоянию до второй по близости точки.

<a id="entry-c471bbb5df68dc"></a>

### `RETURN_DISTANCE2_SUB`

Значение `4` · Перечисление `CellularReturnType`

Расстояние до ближайшей точки вычитается из расстояния до второй по близости точки.

<a id="entry-10c0fc9f0a9018"></a>

### `RETURN_DISTANCE2_MUL`

Значение `5` · Перечисление `CellularReturnType`

Расстояние до ближайшей точки умножается на расстояние до второй по ближайшей точке.

<a id="entry-c387fb294f4974"></a>

### `RETURN_DISTANCE2_DIV`

Значение `6` · Перечисление `CellularReturnType`

Расстояние до ближайшей точки делится на расстояние до второй по ближайшей точке.

<a id="entry-ebc730981651e1"></a>

### `DOMAIN_WARP_SIMPLEX`

Значение `0` · Перечисление `DomainWarpType`

Домен деформируется с помощью алгоритма симплексного шума.

<a id="entry-415329f67c00ab"></a>

### `DOMAIN_WARP_SIMPLEX_REDUCED`

Значение `1` · Перечисление `DomainWarpType`

Домен деформируется с использованием упрощенной версии алгоритма симплексного шума.

<a id="entry-215f6117978cf1"></a>

### `DOMAIN_WARP_BASIC_GRID`

Значение `2` · Перечисление `DomainWarpType`

Домен деформируется с помощью простой сетки шума (не такой гладкой, как другие методы, но более производительной).

<a id="entry-af61d570e80738"></a>

### `DOMAIN_WARP_FRACTAL_NONE`

Значение `0` · Перечисление `DomainWarpFractalType`

Отсутствие фрактального шума, деформирующего пространство.

<a id="entry-1d6de5b33fda28"></a>

### `DOMAIN_WARP_FRACTAL_PROGRESSIVE`

Значение `1` · Перечисление `DomainWarpFractalType`

Пространство постепенно деформируется, октава за октавой, что приводит к более "жидкому" искажению.

<a id="entry-f8f9466ec78c98"></a>

### `DOMAIN_WARP_FRACTAL_INDEPENDENT`

Значение `2` · Перечисление `DomainWarpFractalType`

Искривление пространства происходит независимо для каждой октавы, что приводит к более хаотичным искажениям.

## Дополнительные методы в дампе Windows

<a id="entry-1916a690fa2d7e"></a>

### `set_noise_type(type: enum::FastNoiseLite.NoiseType) → void`

[fastnoise_lite.cpp, строка 85](../source/modules/0dc8a9e680d1ed.html#f3)

Записывает значение свойства `noise_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b1b8a25ec8fe85"></a>

### `get_noise_type() → enum::FastNoiseLite.NoiseType`

[fastnoise_lite.cpp, строка 92](../source/modules/0dc8a9e680d1ed.html#f4)

Возвращает значение свойства `noise_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efe7e8eddfba90"></a>

### `set_seed(seed: int) → void`

[fastnoise_lite.cpp, строка 96](../source/modules/0dc8a9e680d1ed.html#f5)

Записывает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32aff93e1394d8"></a>

### `get_seed() → int`

[fastnoise_lite.cpp, строка 103](../source/modules/0dc8a9e680d1ed.html#f6)

Возвращает значение свойства `seed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0a50da4bd00b3"></a>

### `set_frequency(freq: float) → void`

[fastnoise_lite.cpp, строка 107](../source/modules/0dc8a9e680d1ed.html#f7)

Записывает значение свойства `frequency`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bcdd4f2ce2192"></a>

### `get_frequency() → float`

[fastnoise_lite.cpp, строка 113](../source/modules/0dc8a9e680d1ed.html#f8)

Возвращает значение свойства `frequency`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b896583cc39517"></a>

### `set_offset(offset: Vector3) → void`

[fastnoise_lite.cpp, строка 117](../source/modules/0dc8a9e680d1ed.html#f9)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-748516d37187b3"></a>

### `get_offset() → Vector3`

[fastnoise_lite.cpp, строка 122](../source/modules/0dc8a9e680d1ed.html#f10)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-951c5b956942d1"></a>

### `set_fractal_type(type: enum::FastNoiseLite.FractalType) → void`

[fastnoise_lite.cpp, строка 128](../source/modules/0dc8a9e680d1ed.html#f11)

Записывает значение свойства `fractal_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a307f5cc11b311"></a>

### `get_fractal_type() → enum::FastNoiseLite.FractalType`

[fastnoise_lite.cpp, строка 135](../source/modules/0dc8a9e680d1ed.html#f12)

Возвращает значение свойства `fractal_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-02153a1e85e98d"></a>

### `set_fractal_octaves(octave_count: int) → void`

[fastnoise_lite.cpp, строка 139](../source/modules/0dc8a9e680d1ed.html#f13)

Записывает значение свойства `fractal_octaves`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97ff7d992e8504"></a>

### `get_fractal_octaves() → int`

[fastnoise_lite.cpp, строка 145](../source/modules/0dc8a9e680d1ed.html#f14)

Возвращает значение свойства `fractal_octaves`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d2301e222431ff"></a>

### `set_fractal_lacunarity(lacunarity: float) → void`

[fastnoise_lite.cpp, строка 149](../source/modules/0dc8a9e680d1ed.html#f15)

Записывает значение свойства `fractal_lacunarity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-339255eac8aaac"></a>

### `get_fractal_lacunarity() → float`

[fastnoise_lite.cpp, строка 155](../source/modules/0dc8a9e680d1ed.html#f16)

Возвращает значение свойства `fractal_lacunarity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-26b8f623e75c6d"></a>

### `set_fractal_gain(gain: float) → void`

[fastnoise_lite.cpp, строка 159](../source/modules/0dc8a9e680d1ed.html#f17)

Записывает значение свойства `fractal_gain`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb367972f685ca"></a>

### `get_fractal_gain() → float`

[fastnoise_lite.cpp, строка 165](../source/modules/0dc8a9e680d1ed.html#f18)

Возвращает значение свойства `fractal_gain`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-68532fb04e8c5e"></a>

### `set_fractal_weighted_strength(weighted_strength: float) → void`

[fastnoise_lite.cpp, строка 169](../source/modules/0dc8a9e680d1ed.html#f19)

Записывает значение свойства `fractal_weighted_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c6be77e31f384"></a>

### `get_fractal_weighted_strength() → float`

[fastnoise_lite.cpp, строка 174](../source/modules/0dc8a9e680d1ed.html#f20)

Возвращает значение свойства `fractal_weighted_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-481aab6cd1096a"></a>

### `set_fractal_ping_pong_strength(ping_pong_strength: float) → void`

[fastnoise_lite.cpp, строка 178](../source/modules/0dc8a9e680d1ed.html#f21)

Записывает значение свойства `fractal_ping_pong_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26a3c31edf00b8"></a>

### `get_fractal_ping_pong_strength() → float`

[fastnoise_lite.cpp, строка 183](../source/modules/0dc8a9e680d1ed.html#f22)

Возвращает значение свойства `fractal_ping_pong_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-83530589294161"></a>

### `set_cellular_distance_function(func: enum::FastNoiseLite.CellularDistanceFunction) → void`

[fastnoise_lite.cpp, строка 189](../source/modules/0dc8a9e680d1ed.html#f23)

Записывает значение свойства `cellular_distance_function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b8f0835b2b652e"></a>

### `get_cellular_distance_function() → enum::FastNoiseLite.CellularDistanceFunction`

[fastnoise_lite.cpp, строка 195](../source/modules/0dc8a9e680d1ed.html#f24)

Возвращает значение свойства `cellular_distance_function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cdd3440fecab0a"></a>

### `set_cellular_jitter(jitter: float) → void`

[fastnoise_lite.cpp, строка 199](../source/modules/0dc8a9e680d1ed.html#f25)

Записывает значение свойства `cellular_jitter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-165379c4d4f4fb"></a>

### `get_cellular_jitter() → float`

[fastnoise_lite.cpp, строка 205](../source/modules/0dc8a9e680d1ed.html#f26)

Возвращает значение свойства `cellular_jitter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3875a016aa7fef"></a>

### `set_cellular_return_type(ret: enum::FastNoiseLite.CellularReturnType) → void`

[fastnoise_lite.cpp, строка 209](../source/modules/0dc8a9e680d1ed.html#f27)

Записывает значение свойства `cellular_return_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a52eb12f15973"></a>

### `get_cellular_return_type() → enum::FastNoiseLite.CellularReturnType`

[fastnoise_lite.cpp, строка 215](../source/modules/0dc8a9e680d1ed.html#f28)

Возвращает значение свойства `cellular_return_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6b6531de1f27e"></a>

### `set_domain_warp_enabled(domain_warp_enabled: bool) → void`

[fastnoise_lite.cpp, строка 221](../source/modules/0dc8a9e680d1ed.html#f29)

Записывает значение свойства `domain_warp_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9db2409052df5a"></a>

### `is_domain_warp_enabled() → bool`

[fastnoise_lite.cpp, строка 229](../source/modules/0dc8a9e680d1ed.html#f30)

Возвращает значение свойства `domain_warp_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45c9931651e4a1"></a>

### `set_domain_warp_type(domain_warp_type: enum::FastNoiseLite.DomainWarpType) → void`

[fastnoise_lite.cpp, строка 233](../source/modules/0dc8a9e680d1ed.html#f31)

Записывает значение свойства `domain_warp_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a63d325f8fe736"></a>

### `get_domain_warp_type() → enum::FastNoiseLite.DomainWarpType`

[fastnoise_lite.cpp, строка 239](../source/modules/0dc8a9e680d1ed.html#f32)

Возвращает значение свойства `domain_warp_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-744b45839fe75f"></a>

### `set_domain_warp_amplitude(domain_warp_amplitude: float) → void`

[fastnoise_lite.cpp, строка 243](../source/modules/0dc8a9e680d1ed.html#f33)

Записывает значение свойства `domain_warp_amplitude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc17016935ba4f"></a>

### `get_domain_warp_amplitude() → float`

[fastnoise_lite.cpp, строка 248](../source/modules/0dc8a9e680d1ed.html#f34)

Возвращает значение свойства `domain_warp_amplitude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4c42c36654e7bb"></a>

### `set_domain_warp_frequency(domain_warp_frequency: float) → void`

[fastnoise_lite.cpp, строка 252](../source/modules/0dc8a9e680d1ed.html#f35)

Записывает значение свойства `domain_warp_frequency`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e7771ba17bed1a"></a>

### `get_domain_warp_frequency() → float`

[fastnoise_lite.cpp, строка 258](../source/modules/0dc8a9e680d1ed.html#f36)

Возвращает значение свойства `domain_warp_frequency`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06e4bb0e2307ee"></a>

### `set_domain_warp_fractal_type(domain_warp_fractal_type: enum::FastNoiseLite.DomainWarpFractalType) → void`

[fastnoise_lite.cpp, строка 262](../source/modules/0dc8a9e680d1ed.html#f37)

Записывает значение свойства `domain_warp_fractal_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7dbc2afe1ca1fe"></a>

### `get_domain_warp_fractal_type() → enum::FastNoiseLite.DomainWarpFractalType`

[fastnoise_lite.cpp, строка 269](../source/modules/0dc8a9e680d1ed.html#f38)

Возвращает значение свойства `domain_warp_fractal_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bd75b14513021b"></a>

### `set_domain_warp_fractal_octaves(domain_warp_octave_count: int) → void`

[fastnoise_lite.cpp, строка 273](../source/modules/0dc8a9e680d1ed.html#f39)

Записывает значение свойства `domain_warp_fractal_octaves`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d8c49917f3840"></a>

### `get_domain_warp_fractal_octaves() → int`

[fastnoise_lite.cpp, строка 279](../source/modules/0dc8a9e680d1ed.html#f40)

Возвращает значение свойства `domain_warp_fractal_octaves`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-49930b39f6ec21"></a>

### `set_domain_warp_fractal_lacunarity(domain_warp_lacunarity: float) → void`

[fastnoise_lite.cpp, строка 283](../source/modules/0dc8a9e680d1ed.html#f41)

Записывает значение свойства `domain_warp_fractal_lacunarity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c5549bb642931"></a>

### `get_domain_warp_fractal_lacunarity() → float`

[fastnoise_lite.cpp, строка 289](../source/modules/0dc8a9e680d1ed.html#f42)

Возвращает значение свойства `domain_warp_fractal_lacunarity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-77185ad0076065"></a>

### `set_domain_warp_fractal_gain(domain_warp_gain: float) → void`

[fastnoise_lite.cpp, строка 293](../source/modules/0dc8a9e680d1ed.html#f43)

Записывает значение свойства `domain_warp_fractal_gain`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ef09a5c45d03a"></a>

### `get_domain_warp_fractal_gain() → float`

[fastnoise_lite.cpp, строка 299](../source/modules/0dc8a9e680d1ed.html#f44)

Возвращает значение свойства `domain_warp_fractal_gain`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/noise/fastnoise_lite.cpp](../source/modules/0dc8a9e680d1ed.html)
