# OpenXRFrameSynthesisExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRFrameSynthesisExtension.xml)

Расширение OpenXR Frame synthesis позволяет выполнять расширенную репроекцию при более низкой частоте кадров.

Этот класс реализует [расширение синтеза кадров OpenXR](https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html#XR_EXT_frame_synthesis). При включении в настройках проекта и поддержке используемой среды выполнения XR синтез кадров использует передовые методы репроекции для внедрения дополнительных кадров, чтобы ваше XR-изображение отображалось с полной частотой кадров устройства.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0557f4b9db654d"></a>

### `is_available() → bool`

[openxr_frame_synthesis_extension.cpp, строка 356](../source/modules/9bcd706eda05f0.html#f15)

Модификаторы `const`

Возвращает `true`, если синтез кадров включен в настройках проекта и текущая среда выполнения XR поддерживает синтез кадров. Возвращаемое значение будет действительно только после инициализации OpenXR.

<a id="entry-9b0d0606b312ad"></a>

### `skip_next_frame() → void`

[openxr_frame_synthesis_extension.cpp, строка 406](../source/modules/9bcd706eda05f0.html#f23)

Добавляет в очередь следующий кадр, который будет пропущен при передаче данных о векторе движения и глубине. Вызывайте эту функцию после телепортации игрока или аналогичного действия, которое переместило игрока, чтобы предотвратить некорректные результаты перепроецирования из-за этого движения.

## Свойства

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `false`

Включить синтез кадров. Когда `true` в среду выполнения XR поступают данные о векторе движения и глубине.

<a id="entry-022567c74b6122"></a>

### `relax_frame_interval`

Тип `bool` · Запись `set_relax_frame_interval` · Чтение `get_relax_frame_interval` · По умолчанию `false`

Если `true`, это указывает среде выполнения XR, что мы будем предоставлять кадры со значительно сниженной частотой. Включите эту опцию, если вы ожидаете, что ваше приложение будет работать с низкой частотой кадров, и хотите внедрять несколько перепроецированных кадров.

## Дополнительные методы в дампе Windows

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[openxr_frame_synthesis_extension.cpp, строка 360](../source/modules/9bcd706eda05f0.html#f16)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c732db83f18ceb"></a>

### `set_enabled(enable: bool) → void`

[openxr_frame_synthesis_extension.cpp, строка 364](../source/modules/9bcd706eda05f0.html#f17)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13c4fd3bcdf051"></a>

### `get_relax_frame_interval() → bool`

[openxr_frame_synthesis_extension.cpp, строка 377](../source/modules/9bcd706eda05f0.html#f18)

Возвращает значение свойства `relax_frame_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bf49caed1b29a7"></a>

### `set_relax_frame_interval(relax_frame_interval: bool) → void`

[openxr_frame_synthesis_extension.cpp, строка 381](../source/modules/9bcd706eda05f0.html#f19)

Записывает значение свойства `relax_frame_interval`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/openxr/extensions/openxr_frame_synthesis_extension.cpp](../source/modules/9bcd706eda05f0.html)
