# AudioEffectRecord

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectRecord.xml)

Аудиоэффект, используемый для записи звука с аудиошины.

Позволяет пользователю записывать звук с аудиошины в файл [AudioStreamWAV](type-AudioStreamWAV.md). При использовании на главной аудиошине это включает весь аудиовыход Godot.
В отличие от [AudioEffectCapture](type-AudioEffectCapture.md), этот эффект кодирует запись в заданном формате (8-бит, 16-бит или сжатый), а не предоставляет доступ к исходным аудиосэмплам.
Может использоваться (с [AudioStreamMicrophone](type-AudioStreamMicrophone.md)) для записи с микрофона.
**Примечание:** `ProjectSettings.audio/driver/enable_input` должен быть `true` для корректной работы аудиовхода. См. также описание этого параметра для получения информации о разрешениях и настройках конфиденциальности операционной системы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Recording with microphone](../manual/tutorials/audio/recording_with_microphone.html)
- [Audio Microphone Record Demo](https://godotengine.org/asset-library/asset/2760)

## Методы

<a id="entry-6094e58dfa4275"></a>

### `get_recording() → AudioStreamWAV`

[audio_effect_record.cpp, строка 199](../source/servers/04885bdc3e774d.html#f15)

Модификаторы `const`

Возвращает записанный образец.

<a id="entry-e022a8ee61a8f7"></a>

### `is_recording_active() → bool`

[audio_effect_record.cpp, строка 183](../source/servers/04885bdc3e774d.html#f12)

Модификаторы `const`

Возвращает, активна ли запись или нет.

<a id="entry-56f0b861b52b10"></a>

### `set_recording_active(record: bool) → void`

[audio_effect_record.cpp, строка 168](../source/servers/04885bdc3e774d.html#f11)

Если `true`, звук будет записан. Обратите внимание, что перезапуск записи удалит ранее записанный сэмпл.

## Свойства

<a id="entry-c74eb13e2c9539"></a>

### `format`

Тип `int` · Запись `set_format` · Чтение `get_format` · Перечисление `AudioStreamWAV.Format` · По умолчанию `1`

Указывает формат, в котором будет записан сэмпл.

## Дополнительные методы в дампе Windows

<a id="entry-f22009173540a2"></a>

### `set_format(format: enum::AudioStreamWAV.Format) → void`

[audio_effect_record.cpp, строка 191](../source/servers/04885bdc3e774d.html#f13)

Записывает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5df66442d341ce"></a>

### `get_format() → enum::AudioStreamWAV.Format`

[audio_effect_record.cpp, строка 195](../source/servers/04885bdc3e774d.html#f14)

Возвращает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_record.cpp](../source/servers/04885bdc3e774d.html)
