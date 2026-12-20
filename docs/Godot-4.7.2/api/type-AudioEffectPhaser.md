# AudioEffectPhaser

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectPhaser.xml)

Добавляет эффект фазера к аудиошине.
Создает несколько режекторных и пиковых фильтров, которые изменяют частоту дискретизации.

Эффект «фазер» создает копию исходного звука, фаза которого изменяется по-разному во всем частотном спектре, с использованием ряда всепропускающих фильтрующих каскадов (6 в этом эффекте). Эта копия модулируется низкочастотным осциллятором и объединяется с исходным звуком, в результате чего образуются пики и впадины, которые распространяются по всему спектру.
Этот эффект можно использовать для создания «стеклянного» или «пузырчатого» звука.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-d550a7dbb4c59a"></a>

### `depth`

Тип `float` · Запись `set_depth` · Чтение `get_depth` · По умолчанию `1.0`

Интенсивность эффекта. Значение может варьироваться от 0,1 до 4,0.

<a id="entry-fd6b170009017d"></a>

### `feedback`

Тип `float` · Запись `set_feedback` · Чтение `get_feedback` · По умолчанию `0.7`

Коэффициент громкости отфильтрованного звука, поступающего обратно на всепропускающие фильтры. Чем выше значение, тем резче и громче пиковые фильтры, создаваемые эффектом. Значение может варьироваться от 0,1 до 0,9.

<a id="entry-25bc86b28ceba4"></a>

### `range_max_hz`

Тип `float` · Запись `set_range_max_hz` · Чтение `get_range_max_hz` · По умолчанию `1600.0`

Определяет максимальную частоту, на которую влияют модуляции низкочастотного генератора, в Гц. Значение может варьироваться от 10 до 10000.

<a id="entry-f9835ae57934ef"></a>

### `range_min_hz`

Тип `float` · Запись `set_range_min_hz` · Чтение `get_range_min_hz` · По умолчанию `440.0`

Определяет минимальную частоту, на которую влияют модуляции низкочастотного генератора, в Гц. Значение может варьироваться от 10 до 10000.

<a id="entry-9c5d293c9a3412"></a>

### `rate_hz`

Тип `float` · Запись `set_rate_hz` · Чтение `get_rate_hz` · По умолчанию `0.5`

Регулирует частоту изменения эффекта в Гц в пределах частотного диапазона. Значение может варьироваться от 0,01 до 20.

## Дополнительные методы в дампе Windows

<a id="entry-1dac7b4fd223a7"></a>

### `set_range_min_hz(hz: float) → void`

[audio_effect_phaser.cpp, строка 92](../source/servers/1336871a552fd4.html#f2)

Записывает значение свойства `range_min_hz`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-157ad0266881b7"></a>

### `get_range_min_hz() → float`

[audio_effect_phaser.cpp, строка 96](../source/servers/1336871a552fd4.html#f3)

Возвращает значение свойства `range_min_hz`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8795102002268b"></a>

### `set_range_max_hz(hz: float) → void`

[audio_effect_phaser.cpp, строка 100](../source/servers/1336871a552fd4.html#f4)

Записывает значение свойства `range_max_hz`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1de333313dee84"></a>

### `get_range_max_hz() → float`

[audio_effect_phaser.cpp, строка 104](../source/servers/1336871a552fd4.html#f5)

Возвращает значение свойства `range_max_hz`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-711270314b87b9"></a>

### `set_rate_hz(hz: float) → void`

[audio_effect_phaser.cpp, строка 108](../source/servers/1336871a552fd4.html#f6)

Записывает значение свойства `rate_hz`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4937859240be28"></a>

### `get_rate_hz() → float`

[audio_effect_phaser.cpp, строка 112](../source/servers/1336871a552fd4.html#f7)

Возвращает значение свойства `rate_hz`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ab26b13daee380"></a>

### `set_feedback(fbk: float) → void`

[audio_effect_phaser.cpp, строка 116](../source/servers/1336871a552fd4.html#f8)

Записывает значение свойства `feedback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d4159d19413fb"></a>

### `get_feedback() → float`

[audio_effect_phaser.cpp, строка 120](../source/servers/1336871a552fd4.html#f9)

Возвращает значение свойства `feedback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cfb13ccb39a5ce"></a>

### `set_depth(depth: float) → void`

[audio_effect_phaser.cpp, строка 124](../source/servers/1336871a552fd4.html#f10)

Записывает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d897ae4e14dcba"></a>

### `get_depth() → float`

[audio_effect_phaser.cpp, строка 128](../source/servers/1336871a552fd4.html#f11)

Возвращает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_phaser.cpp](../source/servers/1336871a552fd4.html)
