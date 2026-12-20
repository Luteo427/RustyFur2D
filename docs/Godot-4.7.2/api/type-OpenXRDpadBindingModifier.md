# OpenXRDpadBindingModifier

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRIPBindingModifier](type-OpenXRIPBindingModifier.md) → [OpenXRBindingModifier](type-OpenXRBindingModifier.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRDpadBindingModifier.xml)

Модификатор привязки DPad преобразует входные данные оси в выходные данные dpad.

Модификатор привязки DPad преобразует ввод оси в вывод dpad, эмулируя DPad. Новые пути ввода для каждого направления dpad будут добавлены в профиль взаимодействия. При привязке к действиям будет активирована эмуляция DPad. Вам **не** следует объединять вводы dpad с обычными вводами в одном наборе действий для одного и того же элемента управления, это приведет к возврату ошибки при отправке предлагаемых привязок в OpenXR.
Подробные сведения см. на [XR_EXT_dpad_binding](https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html#XR_EXT_dpad_binding).
**Примечание:** Если расширение модификатора привязки DPad включено, все пути привязки dpad будут доступны в карте действий. Добавление модификатора в профиль взаимодействия позволяет дополнительно настроить поведение.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-5efc92f7de398c"></a>

### `action_set`

Тип `OpenXRActionSet` · Запись `set_action_set` · Чтение `get_action_set`

Набор действий, для которых активен этот модификатор привязки dpad.

<a id="entry-d09f7168d3a79f"></a>

### `center_region`

Тип `float` · Запись `set_center_region` · Чтение `get_center_region` · По умолчанию `0.1`

Центральная область, в которой центральное положение нашего dpad возвращает `true`.

<a id="entry-4bfc438182d8ee"></a>

### `input_path`

Тип `String` · Запись `set_input_path` · Чтение `get_input_path` · По умолчанию `""`

Входной путь для этого модификатора привязки dpad.

<a id="entry-001f887dadea71"></a>

### `is_sticky`

Тип `bool` · Запись `set_is_sticky` · Чтение `get_is_sticky` · По умолчанию `false`

Если `false`, когда джойстик входит в новую зону dpad, это становится `true`. 
Если `true`, когда джойстик остается в активной зоне dpad, тогда остается `true`, даже если мы пересекаемся с другой зоной.

<a id="entry-bd74f1931f495d"></a>

### `off_haptic`

Тип `OpenXRHapticBase` · Запись `set_off_haptic` · Чтение `get_off_haptic`

Тактильный импульс, генерируемый, когда пользователь отпускает клавишу ввода.

<a id="entry-b85d8d5b60fcb8"></a>

### `on_haptic`

Тип `OpenXRHapticBase` · Запись `set_on_haptic` · Чтение `get_on_haptic`

Тактильный импульс, генерируемый при нажатии пользователем кнопки ввода.

<a id="entry-f692fb11917a2d"></a>

### `threshold`

Тип `float` · Запись `set_threshold` · Чтение `get_threshold` · По умолчанию `0.6`

Когда наше входное значение равно или больше этого значения, наш dpad в этом направлении становится `true`. Он остается `true` до тех пор, пока не станет ниже значения `threshold_released`.

<a id="entry-acdd7f989a5e68"></a>

### `threshold_released`

Тип `float` · Запись `set_threshold_released` · Чтение `get_threshold_released` · По умолчанию `0.4`

Когда наше входное значение падает ниже этого значения, наш выход становится `false`.

<a id="entry-5e5a103336fabd"></a>

### `wedge_angle`

Тип `float` · Запись `set_wedge_angle` · Чтение `get_wedge_angle` · По умолчанию `1.5707964`

Угол каждого клина, определяющий 4 направления эмулируемого dpad.

## Дополнительные методы в дампе Windows

<a id="entry-037511d92adb53"></a>

### `set_action_set(action_set: OpenXRActionSet) → void`

[openxr_dpad_binding_extension.cpp, строка 127](../source/modules/73c1d0b75f0bc9.html#f7)

Записывает значение свойства `action_set`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-655ca667d938b5"></a>

### `get_action_set() → OpenXRActionSet`

[openxr_dpad_binding_extension.cpp, строка 131](../source/modules/73c1d0b75f0bc9.html#f8)

Возвращает значение свойства `action_set`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35ff6228431015"></a>

### `set_input_path(input_path: String) → void`

[openxr_dpad_binding_extension.cpp, строка 135](../source/modules/73c1d0b75f0bc9.html#f9)

Записывает значение свойства `input_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2176d3b717c38d"></a>

### `get_input_path() → String`

[openxr_dpad_binding_extension.cpp, строка 140](../source/modules/73c1d0b75f0bc9.html#f10)

Возвращает значение свойства `input_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5c6c57f8384d8"></a>

### `set_threshold(threshold: float) → void`

[openxr_dpad_binding_extension.cpp, строка 144](../source/modules/73c1d0b75f0bc9.html#f11)

Записывает значение свойства `threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-18620d6716c1e2"></a>

### `get_threshold() → float`

[openxr_dpad_binding_extension.cpp, строка 152](../source/modules/73c1d0b75f0bc9.html#f12)

Возвращает значение свойства `threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c04e66ffd85d5"></a>

### `set_threshold_released(threshold_released: float) → void`

[openxr_dpad_binding_extension.cpp, строка 157](../source/modules/73c1d0b75f0bc9.html#f13)

Записывает значение свойства `threshold_released`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d8d819a3e4d633"></a>

### `get_threshold_released() → float`

[openxr_dpad_binding_extension.cpp, строка 165](../source/modules/73c1d0b75f0bc9.html#f14)

Возвращает значение свойства `threshold_released`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1f677037301850"></a>

### `set_center_region(center_region: float) → void`

[openxr_dpad_binding_extension.cpp, строка 170](../source/modules/73c1d0b75f0bc9.html#f15)

Записывает значение свойства `center_region`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c1f1c8fab95419"></a>

### `get_center_region() → float`

[openxr_dpad_binding_extension.cpp, строка 178](../source/modules/73c1d0b75f0bc9.html#f16)

Возвращает значение свойства `center_region`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c3bb43ba63dfe"></a>

### `set_wedge_angle(wedge_angle: float) → void`

[openxr_dpad_binding_extension.cpp, строка 183](../source/modules/73c1d0b75f0bc9.html#f17)

Записывает значение свойства `wedge_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4e432726b8008"></a>

### `get_wedge_angle() → float`

[openxr_dpad_binding_extension.cpp, строка 189](../source/modules/73c1d0b75f0bc9.html#f18)

Возвращает значение свойства `wedge_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d580180ca4fff5"></a>

### `set_is_sticky(is_sticky: bool) → void`

[openxr_dpad_binding_extension.cpp, строка 205](../source/modules/73c1d0b75f0bc9.html#f21)

Записывает значение свойства `is_sticky`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80ca1380deccca"></a>

### `get_is_sticky() → bool`

[openxr_dpad_binding_extension.cpp, строка 211](../source/modules/73c1d0b75f0bc9.html#f22)

Возвращает значение свойства `is_sticky`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98d01d3c044c3c"></a>

### `set_on_haptic(haptic: OpenXRHapticBase) → void`

[openxr_dpad_binding_extension.cpp, строка 216](../source/modules/73c1d0b75f0bc9.html#f23)

Записывает значение свойства `on_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-53bba165533673"></a>

### `get_on_haptic() → OpenXRHapticBase`

[openxr_dpad_binding_extension.cpp, строка 221](../source/modules/73c1d0b75f0bc9.html#f24)

Возвращает значение свойства `on_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fde21b602b7b43"></a>

### `set_off_haptic(haptic: OpenXRHapticBase) → void`

[openxr_dpad_binding_extension.cpp, строка 225](../source/modules/73c1d0b75f0bc9.html#f25)

Записывает значение свойства `off_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a013a08778e85"></a>

### `get_off_haptic() → OpenXRHapticBase`

[openxr_dpad_binding_extension.cpp, строка 230](../source/modules/73c1d0b75f0bc9.html#f26)

Возвращает значение свойства `off_haptic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/openxr_dpad_binding_extension.cpp](../source/modules/73c1d0b75f0bc9.html)
- [modules/openxr/extensions/openxr_dpad_binding_extension.h](../source/modules/a4a057c370cc80.html)
