# AudioEffectHardLimiter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectHardLimiter.xml)

Добавляет эффект ограничения громкости к аудиошине.
Предотвращает превышение аудиосигналом заданного уровня громкости.

«Ограничитель» не позволяет аудиосигналам превышать заданный пороговый уровень громкости в дБ. Жесткие ограничители прогнозируют пиковые значения громкости и плавно снижают усиление, когда пиковое значение превышает пороговый уровень, чтобы предотвратить клиппинг. Он сохраняет форму сигнала и предотвращает его превышение порогового уровня. Рекомендуется добавить его на мастер-шину в качестве меры безопасности, чтобы предотвратить внезапные пиковые значения громкости и искажения, вызванные клиппингом, когда громкость превышает 0 дБ.
Если клиппинг желателен, рассмотрите `AudioEffectDistortion.MODE_CLIP`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-f09d6074527e03"></a>

### `ceiling_db`

Тип `float` · Запись `set_ceiling_db` · Чтение `get_ceiling_db` · По умолчанию `-0.3`

Максимально допустимое значение формы сигнала в дБ. Это значение может варьироваться от -24 до 0.
Значение по умолчанию -0,3 предотвращает пересечение потенциальных межвыборочных пиков (ISP) 0 дБ, что может вызвать небольшие искажения на некоторых старых устройствах.

<a id="entry-6a61b6b096e6d3"></a>

### `pre_gain_db`

Тип `float` · Запись `set_pre_gain_db` · Чтение `get_pre_gain_db` · По умолчанию `0.0`

Коэффициент усиления до ограничения, в дБ. Значение может варьироваться от -24 до 24.

<a id="entry-b5a5f25121dcc3"></a>

### `release`

Тип `float` · Запись `set_release` · Чтение `get_release` · По умолчанию `0.1`

Время в секундах, необходимое для полного снятия снижения усиления. Значение может варьироваться от 0,01 до 3.

## Дополнительные методы в дампе Windows

<a id="entry-304010d5973b47"></a>

### `set_ceiling_db(ceiling: float) → void`

[audio_effect_hard_limiter.cpp, строка 125](../source/servers/135e5fe1db0d23.html#f2)

Записывает значение свойства `ceiling_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5fedec404fad"></a>

### `get_ceiling_db() → float`

[audio_effect_hard_limiter.cpp, строка 129](../source/servers/135e5fe1db0d23.html#f3)

Возвращает значение свойства `ceiling_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5e8e04eac02332"></a>

### `set_pre_gain_db(pre_gain: float) → void`

[audio_effect_hard_limiter.cpp, строка 137](../source/servers/135e5fe1db0d23.html#f5)

Записывает значение свойства `pre_gain_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5d64d634d2be58"></a>

### `get_pre_gain_db() → float`

[audio_effect_hard_limiter.cpp, строка 133](../source/servers/135e5fe1db0d23.html#f4)

Возвращает значение свойства `pre_gain_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9dab78104ae14c"></a>

### `set_release(release: float) → void`

[audio_effect_hard_limiter.cpp, строка 145](../source/servers/135e5fe1db0d23.html#f7)

Записывает значение свойства `release`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ccb3110480759d"></a>

### `get_release() → float`

[audio_effect_hard_limiter.cpp, строка 141](../source/servers/135e5fe1db0d23.html#f6)

Возвращает значение свойства `release`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_hard_limiter.cpp](../source/servers/135e5fe1db0d23.html)
