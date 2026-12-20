# OpenXRHapticVibration

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRHapticBase](type-OpenXRHapticBase.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRHapticVibration.xml)

Вибрационная тактильная обратная связь.

Этот ресурс тактильной обратной связи позволяет определить импульс тактильной обратной связи на основе вибрации, который может быть запущен с помощью действий на карте действий OpenXR.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c76c7a21921763"></a>

### `amplitude`

Тип `float` · Запись `set_amplitude` · Чтение `get_amplitude` · По умолчанию `1.0`

Амплитуда импульса между `0.0` и `1.0`.

<a id="entry-76d08c74ccf61e"></a>

### `duration`

Тип `int` · Запись `set_duration` · Чтение `get_duration` · По умолчанию `-1`

Длительность импульса в наносекундах. Используйте `-1` для минимальной длительности импульса для текущего времени выполнения XR.

<a id="entry-f735bdaf2fb463"></a>

### `frequency`

Тип `float` · Запись `set_frequency` · Чтение `get_frequency` · По умолчанию `0.0`

Частота импульса в Гц. `0.0` позволит среде выполнения XR выбрать оптимальную частоту для используемого устройства.

## Дополнительные методы в дампе Windows

<a id="entry-ac010bd4be7ff0"></a>

### `set_duration(duration: int) → void`

[openxr_haptic_feedback.cpp, строка 58](../source/modules/317e05444436e3.html#f2)

Записывает значение свойства `duration`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a37ea106327a4f"></a>

### `get_duration() → int`

[openxr_haptic_feedback.cpp, строка 63](../source/modules/317e05444436e3.html#f3)

Возвращает значение свойства `duration`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38c6a9bdd89a09"></a>

### `set_frequency(frequency: float) → void`

[openxr_haptic_feedback.cpp, строка 67](../source/modules/317e05444436e3.html#f4)

Записывает значение свойства `frequency`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bcdd4f2ce2192"></a>

### `get_frequency() → float`

[openxr_haptic_feedback.cpp, строка 72](../source/modules/317e05444436e3.html#f5)

Возвращает значение свойства `frequency`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9ccd74c78b7aa7"></a>

### `set_amplitude(amplitude: float) → void`

[openxr_haptic_feedback.cpp, строка 76](../source/modules/317e05444436e3.html#f6)

Записывает значение свойства `amplitude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8965f83b89613f"></a>

### `get_amplitude() → float`

[openxr_haptic_feedback.cpp, строка 81](../source/modules/317e05444436e3.html#f7)

Возвращает значение свойства `amplitude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/action_map/openxr_haptic_feedback.cpp](../source/modules/317e05444436e3.html)
