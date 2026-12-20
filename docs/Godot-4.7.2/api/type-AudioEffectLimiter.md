# AudioEffectLimiter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectLimiter.xml)

Добавляет эффект мягкого ограничения звука к аудиошине.

Ограничитель — это звуковой эффект, предназначенный для предотвращения превышения аудиосигналом заданного порогового уровня громкости. Обычно он работает за счет уменьшения громкости или мягкого ограничения сигнала. Рекомендуется добавлять его на мастер-шину, чтобы предотвратить ограничение сигнала при превышении громкости 0 дБ.
Мягкое ограничение начинает уменьшать пики немного ниже порогового уровня громкости и постепенно усиливает свой эффект по мере увеличения входной громкости, так что пороговый уровень никогда не будет превышен.
Если требуется жесткое ограничение сигнала, рассмотрите `AudioEffectDistortion.MODE_CLIP`.

**deprecated** Вместо этого используйте [AudioEffectHardLimiter](type-AudioEffectHardLimiter.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-f09d6074527e03"></a>

### `ceiling_db`

Тип `float` · Запись `set_ceiling_db` · Чтение `get_ceiling_db` · По умолчанию `-0.1`

Максимально допустимое значение формы сигнала в дБ. Значение может варьироваться от -20 до -0,1.

<a id="entry-1180360802ca6b"></a>

### `soft_clip_db`

Тип `float` · Запись `set_soft_clip_db` · Чтение `get_soft_clip_db` · По умолчанию `2.0`

Изменяет громкость ограниченных волн в дБ. Значение может варьироваться от 0 до 6.

<a id="entry-96e75f53d7bf3f"></a>

### `soft_clip_ratio`

Тип `float` · Запись `set_soft_clip_ratio` · Чтение `get_soft_clip_ratio` · По умолчанию `10.0`

Это свойство не влияет на звук. Используйте [AudioEffectHardLimiter](type-AudioEffectHardLimiter.md) вместо него, поскольку этот эффект лимитера устарел.

<a id="entry-d1adaffc4a926d"></a>

### `threshold_db`

Тип `float` · Запись `set_threshold_db` · Чтение `get_threshold_db` · По умолчанию `0.0`

Уровень громкости, с которого начинает работать ограничитель, в дБ. Значение может варьироваться от -30 до 0.

## Дополнительные методы в дампе Windows

<a id="entry-304010d5973b47"></a>

### `set_ceiling_db(ceiling: float) → void`

[audio_effect_limiter.cpp, строка 88](../source/servers/4c1f3f288ed46d.html#f4)

Записывает значение свойства `ceiling_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5fedec404fad"></a>

### `get_ceiling_db() → float`

[audio_effect_limiter.cpp, строка 92](../source/servers/4c1f3f288ed46d.html#f5)

Возвращает значение свойства `ceiling_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1379c8e9fefaf"></a>

### `set_threshold_db(threshold: float) → void`

[audio_effect_limiter.cpp, строка 80](../source/servers/4c1f3f288ed46d.html#f2)

Записывает значение свойства `threshold_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34232043019791"></a>

### `get_threshold_db() → float`

[audio_effect_limiter.cpp, строка 84](../source/servers/4c1f3f288ed46d.html#f3)

Возвращает значение свойства `threshold_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-67a276036f27ec"></a>

### `set_soft_clip_db(soft_clip: float) → void`

[audio_effect_limiter.cpp, строка 96](../source/servers/4c1f3f288ed46d.html#f6)

Записывает значение свойства `soft_clip_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8f88d2f21340d4"></a>

### `get_soft_clip_db() → float`

[audio_effect_limiter.cpp, строка 100](../source/servers/4c1f3f288ed46d.html#f7)

Возвращает значение свойства `soft_clip_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a7f3e533011bcc"></a>

### `set_soft_clip_ratio(soft_clip: float) → void`

[audio_effect_limiter.cpp, строка 104](../source/servers/4c1f3f288ed46d.html#f8)

Записывает значение свойства `soft_clip_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-24c6382b420cd0"></a>

### `get_soft_clip_ratio() → float`

[audio_effect_limiter.cpp, строка 108](../source/servers/4c1f3f288ed46d.html#f9)

Возвращает значение свойства `soft_clip_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_limiter.cpp](../source/servers/4c1f3f288ed46d.html)
