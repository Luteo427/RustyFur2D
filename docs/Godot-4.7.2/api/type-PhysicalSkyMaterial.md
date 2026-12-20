# PhysicalSkyMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicalSkyMaterial.xml)

Материал, определяющий небо для ресурса [Sky](type-Sky.md) с помощью набора физических свойств.

[PhysicalSkyMaterial](type-PhysicalSkyMaterial.md) использует аналитическую модель дневного света Preetham для рисования неба на основе физических свойств. Это приводит к существенно более реалистичному небу, чем [ProceduralSkyMaterial](type-ProceduralSkyMaterial.md), но он немного медленнее и менее гибкий.
[PhysicalSkyMaterial](type-PhysicalSkyMaterial.md) поддерживает только одно солнце. Цвет, энергия и направление солнца берутся из первого [DirectionalLight3D](type-DirectionalLight3D.md) в дереве сцены.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-f61b0d554cad43"></a>

### `energy_multiplier`

Тип `float` · Запись `set_energy_multiplier` · Чтение `get_energy_multiplier` · По умолчанию `1.0`

Множитель общей яркости неба. Более высокие значения дают более яркое небо.

<a id="entry-a46bc7282319d1"></a>

### `ground_color`

Тип `Color` · Запись `set_ground_color` · Чтение `get_ground_color` · По умолчанию `Color(0.1, 0.07, 0.034, 1)`

Изменяет [Color](type-Color.md) в нижней половине неба, чтобы отобразить землю.

<a id="entry-0c60e038dc317a"></a>

### `mie_coefficient`

Тип `float` · Запись `set_mie_coefficient` · Чтение `get_mie_coefficient` · По умолчанию `0.005`

Управляет силой [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering) для неба. Рассеивание Ми (Mie scattering) происходит при столкновении света с более крупными частицами (например, водой). На Земле рассеивание Ми приводит к появлению белесого цвета вокруг солнца и горизонта.

<a id="entry-e6cb71c128a830"></a>

### `mie_color`

Тип `Color` · Запись `set_mie_color` · Чтение `get_mie_color` · По умолчанию `Color(0.69, 0.729, 0.812, 1)`

Управляет [Color](type-Color.md) эффекта [рассеивания Ми](https://en.wikipedia.org/wiki/Mie_scattering). Хотя это и не является физически точным, это позволяет создавать планеты, похожие на инопланетян.

<a id="entry-08728b35a82159"></a>

### `mie_eccentricity`

Тип `float` · Запись `set_mie_eccentricity` · Чтение `get_mie_eccentricity` · По умолчанию `0.8`

Управляет направлением [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering). Значение `1` означает, что когда свет попадает на частицу, он проходит прямо вперед. Значение `-1` означает, что весь свет рассеивается назад.

<a id="entry-2d4b0f43ab8510"></a>

### `night_sky`

Тип `Texture2D` · Запись `set_night_sky` · Чтение `get_night_sky`

[Texture2D](type-Texture2D.md) для ночного неба. Это добавляется к небу, так что если оно достаточно яркое, то может быть видно днем.

<a id="entry-43f814c12f74a5"></a>

### `rayleigh_coefficient`

Тип `float` · Запись `set_rayleigh_coefficient` · Чтение `get_rayleigh_coefficient` · По умолчанию `2.0`

Управляет силой [Рэлеевского рассеяния](https://en.wikipedia.org/wiki/Rayleigh_scattering). Рэлеевское рассеяние возникает при столкновении света с мелкими частицами. Оно отвечает за голубой цвет неба.

<a id="entry-4cdb047dcb88f3"></a>

### `rayleigh_color`

Тип `Color` · Запись `set_rayleigh_color` · Чтение `get_rayleigh_color` · По умолчанию `Color(0.3, 0.405, 0.6, 1)`

Управляет [Color](type-Color.md) [рэлеевского рассеяния](https://en.wikipedia.org/wiki/Rayleigh_scattering). Хотя это и не является физически точным, это позволяет создавать планеты, похожие на инопланетян. Например, если установить для этого параметра красный [Color](type-Color.md), то получится атмосфера, похожая на Марс, с соответствующим синим закатом.

<a id="entry-a35b1d1d42591c"></a>

### `sun_disk_scale`

Тип `float` · Запись `set_sun_disk_scale` · Чтение `get_sun_disk_scale` · По умолчанию `1.0`

Устанавливает размер солнечного диска. Значение по умолчанию основано на воспринимаемом размере Солнца с Земли.

<a id="entry-996a4ed971d7d4"></a>

### `turbidity`

Тип `float` · Запись `set_turbidity` · Чтение `get_turbidity` · По умолчанию `10.0`

Устанавливает толщину атмосферы. Высокая мутность создает туманную атмосферу, а низкая мутность приводит к более чистой атмосфере.

<a id="entry-262e031d45f999"></a>

### `use_debanding`

Тип `bool` · Запись `set_use_debanding` · Чтение `get_use_debanding` · По умолчанию `true`

Если `true`, включается размытие полос. Размытие полос добавляет небольшое количество шума, что помогает уменьшить полосатость, которая появляется из-за плавных изменений цвета в небе.

## Дополнительные методы в дампе Windows

<a id="entry-91fa7c68aedbfb"></a>

### `set_rayleigh_coefficient(rayleigh: float) → void`

[sky_material.cpp, строка 524](../source/scene/45cab102fb2fff.html#f52)

Записывает значение свойства `rayleigh_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc9fe8348b1244"></a>

### `get_rayleigh_coefficient() → float`

[sky_material.cpp, строка 529](../source/scene/45cab102fb2fff.html#f53)

Возвращает значение свойства `rayleigh_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ef3cc7cc1d6b9"></a>

### `set_rayleigh_color(color: Color) → void`

[sky_material.cpp, строка 533](../source/scene/45cab102fb2fff.html#f54)

Записывает значение свойства `rayleigh_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22d186fbad62e8"></a>

### `get_rayleigh_color() → Color`

[sky_material.cpp, строка 538](../source/scene/45cab102fb2fff.html#f55)

Возвращает значение свойства `rayleigh_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c11606ec5b2de0"></a>

### `set_mie_coefficient(mie: float) → void`

[sky_material.cpp, строка 542](../source/scene/45cab102fb2fff.html#f56)

Записывает значение свойства `mie_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e6b69461eab239"></a>

### `get_mie_coefficient() → float`

[sky_material.cpp, строка 547](../source/scene/45cab102fb2fff.html#f57)

Возвращает значение свойства `mie_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-288c3bbfa09bd0"></a>

### `set_mie_eccentricity(eccentricity: float) → void`

[sky_material.cpp, строка 551](../source/scene/45cab102fb2fff.html#f58)

Записывает значение свойства `mie_eccentricity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-18511ba7562e44"></a>

### `get_mie_eccentricity() → float`

[sky_material.cpp, строка 556](../source/scene/45cab102fb2fff.html#f59)

Возвращает значение свойства `mie_eccentricity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e5847682f3d75"></a>

### `set_mie_color(color: Color) → void`

[sky_material.cpp, строка 560](../source/scene/45cab102fb2fff.html#f60)

Записывает значение свойства `mie_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55a562bdc6e001"></a>

### `get_mie_color() → Color`

[sky_material.cpp, строка 565](../source/scene/45cab102fb2fff.html#f61)

Возвращает значение свойства `mie_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c10f24fdfaad7"></a>

### `set_turbidity(turbidity: float) → void`

[sky_material.cpp, строка 569](../source/scene/45cab102fb2fff.html#f62)

Записывает значение свойства `turbidity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a45220beed9c89"></a>

### `get_turbidity() → float`

[sky_material.cpp, строка 574](../source/scene/45cab102fb2fff.html#f63)

Возвращает значение свойства `turbidity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8781ec2546c974"></a>

### `set_sun_disk_scale(scale: float) → void`

[sky_material.cpp, строка 578](../source/scene/45cab102fb2fff.html#f64)

Записывает значение свойства `sun_disk_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2847c34fefdb2"></a>

### `get_sun_disk_scale() → float`

[sky_material.cpp, строка 583](../source/scene/45cab102fb2fff.html#f65)

Возвращает значение свойства `sun_disk_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-927707b3fe17df"></a>

### `set_ground_color(color: Color) → void`

[sky_material.cpp, строка 587](../source/scene/45cab102fb2fff.html#f66)

Записывает значение свойства `ground_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62109204c21709"></a>

### `get_ground_color() → Color`

[sky_material.cpp, строка 592](../source/scene/45cab102fb2fff.html#f67)

Возвращает значение свойства `ground_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85c9a87d2efa93"></a>

### `set_energy_multiplier(multiplier: float) → void`

[sky_material.cpp, строка 596](../source/scene/45cab102fb2fff.html#f68)

Записывает значение свойства `energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78b6ee79d422cb"></a>

### `get_energy_multiplier() → float`

[sky_material.cpp, строка 601](../source/scene/45cab102fb2fff.html#f69)

Возвращает значение свойства `energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b3c3248d61b37"></a>

### `set_use_debanding(use_debanding: bool) → void`

[sky_material.cpp, строка 605](../source/scene/45cab102fb2fff.html#f70)

Записывает значение свойства `use_debanding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ca8e70fc8973c"></a>

### `get_use_debanding() → bool`

[sky_material.cpp, строка 614](../source/scene/45cab102fb2fff.html#f71)

Возвращает значение свойства `use_debanding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-55a2b67f0ea66b"></a>

### `set_night_sky(night_sky: Texture2D) → void`

[sky_material.cpp, строка 618](../source/scene/45cab102fb2fff.html#f72)

Записывает значение свойства `night_sky`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ffc6988b7003bc"></a>

### `get_night_sky() → Texture2D`

[sky_material.cpp, строка 633](../source/scene/45cab102fb2fff.html#f73)

Возвращает значение свойства `night_sky`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/sky_material.cpp](../source/scene/45cab102fb2fff.html)
