# AudioEffectAmplify

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectAmplify.xml)

Добавляет эффект регулировки громкости к аудиошине.

Увеличивает или уменьшает громкость, передаваемую через аудио-шину.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-57ebb92a3fce0b"></a>

### `volume_db`

Тип `float` · Запись `set_volume_db` · Чтение `get_volume_db` · По умолчанию `0.0`

Величина усиления в дБ. Положительные значения делают звук громче, отрицательные — тише. Значение может варьироваться от -80 до 24.

<a id="entry-c7f99949e916b8"></a>

### `volume_linear`

Тип `float` · Запись `set_volume_linear` · Чтение `get_volume_linear`

Величина усиления как линейное значение.
**Примечание:** Этот член изменяет `volume_db` для удобства. Возвращаемое значение эквивалентно результату `@GlobalScope.db_to_linear` для `volume_db`. Установка этого члена эквивалентна установке `volume_db` на результат `@GlobalScope.linear_to_db` для значения.

## Дополнительные методы в дампе Windows

<a id="entry-5c534a9dd729cc"></a>

### `set_volume_db(volume: float) → void`

[audio_effect_amplify.cpp, строка 57](../source/servers/6c6e854c9b5c2d.html#f2)

Записывает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d17de52049e118"></a>

### `get_volume_db() → float`

[audio_effect_amplify.cpp, строка 61](../source/servers/6c6e854c9b5c2d.html#f3)

Возвращает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-036b1289ca4f8e"></a>

### `set_volume_linear(volume: float) → void`

[audio_effect_amplify.cpp, строка 65](../source/servers/6c6e854c9b5c2d.html#f4)

Записывает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37a23c08290df9"></a>

### `get_volume_linear() → float`

[audio_effect_amplify.cpp, строка 69](../source/servers/6c6e854c9b5c2d.html#f5)

Возвращает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_amplify.cpp](../source/servers/6c6e854c9b5c2d.html)
