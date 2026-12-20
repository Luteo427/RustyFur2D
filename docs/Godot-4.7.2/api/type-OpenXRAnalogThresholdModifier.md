# OpenXRAnalogThresholdModifier

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRActionBindingModifier](type-OpenXRActionBindingModifier.md) → [OpenXRBindingModifier](type-OpenXRBindingModifier.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRAnalogThresholdModifier.xml)

Модификатор привязки аналогового порога может преобразовать плавающий входной сигнал в логический входной сигнал с указанными пороговыми значениями.

Модификатор привязки аналогового порога может преобразовать вход с плавающей точкой в логический вход с указанными порогами.
Подробные сведения см. в [XR_VALVE_analog_threshold](https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html#XR_VALVE_analog_threshold).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-bd74f1931f495d"></a>

### `off_haptic`

Тип `OpenXRHapticBase` · Запись `set_off_haptic` · Чтение `get_off_haptic`

Тактильный импульс, генерируемый, когда пользователь отпускает клавишу ввода.

<a id="entry-54129b18f31f5b"></a>

### `off_threshold`

Тип `float` · Запись `set_off_threshold` · Чтение `get_off_threshold` · По умолчанию `0.4`

Когда наше входное значение падает ниже этого значения, наш выход становится `false`.

<a id="entry-b85d8d5b60fcb8"></a>

### `on_haptic`

Тип `OpenXRHapticBase` · Запись `set_on_haptic` · Чтение `get_on_haptic`

Тактильный импульс, генерируемый при нажатии пользователем кнопки ввода.

<a id="entry-41922edd7d236a"></a>

### `on_threshold`

Тип `float` · Запись `set_on_threshold` · Чтение `get_on_threshold` · По умолчанию `0.6`

Когда наше входное значение равно или больше этого значения, наш выход становится `true`. Он остается `true` до тех пор, пока не станет ниже значения `off_threshold`.

## Дополнительные методы в дампе Windows

<a id="entry-f88e32309d8861"></a>

### `set_on_threshold(on_threshold: float) → void`

[openxr_valve_analog_threshold_extension.cpp, строка 102](../source/modules/d835a994e08051.html#f7)

Записывает значение свойства `on_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d28ad1704874d"></a>

### `get_on_threshold() → float`

[openxr_valve_analog_threshold_extension.cpp, строка 109](../source/modules/d835a994e08051.html#f8)

Возвращает значение свойства `on_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f87628c2084f00"></a>

### `set_off_threshold(off_threshold: float) → void`

[openxr_valve_analog_threshold_extension.cpp, строка 113](../source/modules/d835a994e08051.html#f9)

Записывает значение свойства `off_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1223642094ab14"></a>

### `get_off_threshold() → float`

[openxr_valve_analog_threshold_extension.cpp, строка 120](../source/modules/d835a994e08051.html#f10)

Возвращает значение свойства `off_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98d01d3c044c3c"></a>

### `set_on_haptic(haptic: OpenXRHapticBase) → void`

[openxr_valve_analog_threshold_extension.cpp, строка 124](../source/modules/d835a994e08051.html#f11)

Записывает значение свойства `on_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-53bba165533673"></a>

### `get_on_haptic() → OpenXRHapticBase`

[openxr_valve_analog_threshold_extension.cpp, строка 129](../source/modules/d835a994e08051.html#f12)

Возвращает значение свойства `on_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fde21b602b7b43"></a>

### `set_off_haptic(haptic: OpenXRHapticBase) → void`

[openxr_valve_analog_threshold_extension.cpp, строка 133](../source/modules/d835a994e08051.html#f13)

Записывает значение свойства `off_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a013a08778e85"></a>

### `get_off_haptic() → OpenXRHapticBase`

[openxr_valve_analog_threshold_extension.cpp, строка 138](../source/modules/d835a994e08051.html#f14)

Возвращает значение свойства `off_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/openxr_valve_analog_threshold_extension.cpp](../source/modules/d835a994e08051.html)
- [modules/openxr/extensions/openxr_valve_analog_threshold_extension.h](../source/modules/620c89839c1209.html)
