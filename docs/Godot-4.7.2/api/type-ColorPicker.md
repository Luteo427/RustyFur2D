# ColorPicker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VBoxContainer](type-VBoxContainer.md) → [BoxContainer](type-BoxContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ColorPicker.xml)

Виджет, предоставляющий интерфейс для выбора или изменения цвета.

Виджет, предоставляющий интерфейс для выбора или изменения цвета. Он может дополнительно предоставлять такие функции, как сэмплер цвета (пипетка), цветовые режимы и предустановки.
**Примечание:** Этот элемент управления сам по себе является виджетом выбора цвета. Вы можете использовать [ColorPickerButton](type-ColorPickerButton.md) вместо этого, если вам нужна кнопка, которая вызывает [ColorPicker](type-ColorPicker.md) во всплывающем окне.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Tween Interpolation Demo](https://godotengine.org/asset-library/asset/2733)

## Методы

<a id="entry-0f6443b1a797b7"></a>

### `add_preset(color: Color) → void`

[color_picker.cpp, строка 1116](../source/scene/f7fb6c2c4c5d4f.html#f61)

Добавляет заданный цвет в список цветовых предустановок. Предустановки отображаются в палитре цветов, и пользователь может их выбрать.
**Примечание:** Список предустановок предназначен только для *этой* палитры цветов.

<a id="entry-2ed471961fc9b7"></a>

### `add_recent_preset(color: Color) → void`

[color_picker.cpp, строка 1157](../source/scene/f7fb6c2c4c5d4f.html#f62)

Добавляет заданный цвет в список недавних предустановок цвета, чтобы его можно было выбрать позже. Недавние предустановки — это цвета, которые были выбраны недавно, новая предустановка автоматически создается и добавляется в недавние предустановки, когда вы выбираете новый цвет.
**Примечание:** Список недавних предустановок предназначен только для *этого* селектора цветов.

<a id="entry-8c6eea2ab98dc8"></a>

### `erase_preset(color: Color) → void`

[color_picker.cpp, строка 1178](../source/scene/f7fb6c2c4c5d4f.html#f63)

Удаляет указанный цвет из списка цветовых предустановок данной палитры цветов.

<a id="entry-7634bfe37562de"></a>

### `erase_recent_preset(color: Color) → void`

[color_picker.cpp, строка 1217](../source/scene/f7fb6c2c4c5d4f.html#f64)

Удаляет указанный цвет из списка последних предустановок цветов этой палитры цветов.

<a id="entry-a7a95034c2b021"></a>

### `get_presets() → PackedColorArray`

[color_picker.cpp, строка 1241](../source/scene/f7fb6c2c4c5d4f.html#f65)

Модификаторы `const`

Возвращает список цветов в предустановках палитры цветов.

<a id="entry-f6984475eed3fe"></a>

### `get_recent_presets() → PackedColorArray`

[color_picker.cpp, строка 1251](../source/scene/f7fb6c2c4c5d4f.html#f66)

Модификаторы `const`

Возвращает список цветов в последних предустановках палитры цветов.

## Свойства

<a id="entry-222bf80b9a5158"></a>

### `can_add_swatches`

Тип `bool` · Запись `set_can_add_swatches` · Чтение `are_swatches_enabled` · По умолчанию `true`

Если `true`, можно добавлять пресеты в Swatches. Если `false`, кнопка добавления пресетов отключена.

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_pick_color` · Чтение `get_pick_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

Текущий выбранный цвет.

<a id="entry-ff608955d2fdea"></a>

### `color_mode`

Тип `int` · Запись `set_color_mode` · Чтение `get_color_mode` · Перечисление `ColorPicker.ColorModeType` · По умолчанию `0`

Текущий выбранный цветовой режим.

<a id="entry-accfed32f6435c"></a>

### `color_modes_visible`

Тип `bool` · Запись `set_modes_visible` · Чтение `are_modes_visible` · По умолчанию `true`

Если `true`, кнопки цветового режима видны.

<a id="entry-d2ae06606026a6"></a>

### `deferred_mode`

Тип `bool` · Запись `set_deferred_mode` · Чтение `is_deferred_mode` · По умолчанию `false`

Если `true`, цвет будет применен только после того, как пользователь отпустит кнопку мыши, в противном случае он будет применен немедленно, даже при событии движения мыши (что может вызвать проблемы с производительностью).

<a id="entry-2a90ffc72f2af9"></a>

### `edit_alpha`

Тип `bool` · Запись `set_edit_alpha` · Чтение `is_editing_alpha` · По умолчанию `true`

Если `true`, отображается ползунок альфа-канала (непрозрачность).

<a id="entry-63646cce7e0155"></a>

### `edit_intensity`

Тип `bool` · Запись `set_edit_intensity` · Чтение `is_editing_intensity` · По умолчанию `true`

Если `true`, отображается ползунок интенсивности. Интенсивность применяется следующим образом: цвет преобразуется в линейное кодирование, умножается на `2 ** интенсивность`, а затем преобразуется обратно в нелинейное кодирование sRGB.

<a id="entry-a0dbff69bab539"></a>

### `hex_visible`

Тип `bool` · Запись `set_hex_visible` · Чтение `is_hex_visible` · По умолчанию `true`

Если `true`, поле ввода шестнадцатеричного кода цвета будет видимо.

<a id="entry-5ef9f91d3392c1"></a>

### `picker_shape`

Тип `int` · Запись `set_picker_shape` · Чтение `get_picker_shape` · Перечисление `ColorPicker.PickerShapeType` · По умолчанию `0`

Форма представления цветового пространства.

<a id="entry-923d696a8f8111"></a>

### `presets_visible`

Тип `bool` · Запись `set_presets_visible` · Чтение `are_presets_visible` · По умолчанию `true`

Если `true`, отображаются предустановки «Образцы» и «Недавние цвета».

<a id="entry-b6aa4bfad36918"></a>

### `sampler_visible`

Тип `bool` · Запись `set_sampler_visible` · Чтение `is_sampler_visible` · По умолчанию `true`

Если `true`, отображаются цветовой сэмплер и предварительный просмотр цвета.

<a id="entry-e77ab3e9189e70"></a>

### `sliders_visible`

Тип `bool` · Запись `set_sliders_visible` · Чтение `are_sliders_visible` · По умолчанию `true`

Если `true`, цветовые ползунки видны.

## Элементы темы

<a id="entry-677ebf7968661c"></a>

### `focused_not_editing_cursor_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.275)`

Цвет прямоугольника или круга, нарисованного, когда часть фигуры выбора находится в фокусе, но не может быть отредактирована с помощью клавиатуры или джойстика. Отображается *над* фигурой выбора, поэтому следует использовать частично прозрачный цвет, чтобы фигура выбора оставалась видимой.

<a id="entry-e9dbc509c8fe42"></a>

### `center_slider_grabbers`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Переопределяет свойство темы `Slider.center_grabber` ползунков.

<a id="entry-7e68a4ac7cd459"></a>

### `h_width`

Категория темы `constant` · Тип `int` · По умолчанию `30`

Ширина ползунка выбора оттенка.

<a id="entry-847fc0896d586d"></a>

### `label_width`

Категория темы `constant` · Тип `int` · По умолчанию `10`

Минимальная ширина цветных меток рядом с ползунками.

<a id="entry-a5cd3ce25f90be"></a>

### `margin`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Поле вокруг [ColorPicker](type-ColorPicker.md).

<a id="entry-f0abf9c9b30220"></a>

### `sv_height`

Категория темы `constant` · Тип `int` · По умолчанию `256`

Высота поля выбора значения насыщенности.

<a id="entry-445b8b7b9cf91f"></a>

### `sv_width`

Категория темы `constant` · Тип `int` · По умолчанию `256`

Ширина поля выбора значения насыщенности.

<a id="entry-aa066895be0fd7"></a>

### `add_preset`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Добавить предустановку».

<a id="entry-0bc058b98421e2"></a>

### `bar_arrow`

Категория темы `icon` · Тип `Texture2D`

Текстура для захвата стрел (arrow grabber).

<a id="entry-293c7a17646182"></a>

### `color_copy`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки, которая копирует цвет в текстовом формате в буфер обмена.

<a id="entry-e05b9b89173f3c"></a>

### `color_hue`

Категория темы `icon` · Тип `Texture2D`

Пользовательская текстура для ползунка выбора оттенка справа.

<a id="entry-e77b22520cd89d"></a>

### `color_script`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки, переключающей цветной текст на шестнадцатеричный.

<a id="entry-e1aef1cbb65cf6"></a>

### `expanded_arrow`

Категория темы `icon` · Тип `Texture2D`

Значок раскрывающегося меню предустановок цвета в развернутом виде.

<a id="entry-1ad5a0e8e8cccc"></a>

### `folded_arrow`

Категория темы `icon` · Тип `Texture2D`

Значок раскрывающегося меню предустановок цвета в сложенном виде.

<a id="entry-a834e6c4307c05"></a>

### `menu_option`

Категория темы `icon` · Тип `Texture2D`

Значок меню параметров предустановки цвета.

<a id="entry-d649047e2401e7"></a>

### `overbright_indicator`

Категория темы `icon` · Тип `Texture2D`

Индикатор, используемый для сигнализации о том, что значение цвета находится за пределами диапазона 0-1.

<a id="entry-fb340d6f02ddf8"></a>

### `picker_cursor`

Категория темы `icon` · Тип `Texture2D`

Изображение, отображаемое поверх цветового поля/круга (в зависимости от `picker_shape`), обозначающее текущий выбранный цвет.

<a id="entry-b9d1f239726f5e"></a>

### `picker_cursor_bg`

Категория темы `icon` · Тип `Texture2D`

Изображение заливки, отображаемое за курсором выбора.

<a id="entry-49d14a91015080"></a>

### `sample_bg`

Категория темы `icon` · Тип `Texture2D`

Фоновая панель для окна предварительного просмотра цвета (видима, когда цвет полупрозрачен).

<a id="entry-e6ed87521c54ab"></a>

### `sample_revert`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки возврата (виден в середине «старого» цвета, когда он отличается от текущего выбранного цвета). Этот значок модулируется темным цветом, если «старый» цвет достаточно яркий, поэтому значок должен быть ярким, чтобы обеспечить видимость в обоих сценариях.

<a id="entry-4bd9758fd131bc"></a>

### `screen_picker`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки выбора цвета экрана.

<a id="entry-31535505ff0217"></a>

### `shape_circle`

Категория темы `icon` · Тип `Texture2D`

Значок для круглой формы инструмента выбора.

<a id="entry-5e8998ae24588f"></a>

### `shape_rect`

Категория темы `icon` · Тип `Texture2D`

Значок для прямоугольных фигур выбора.

<a id="entry-3c3efed78cb5d7"></a>

### `shape_rect_wheel`

Категория темы `icon` · Тип `Texture2D`

Значок для прямоугольных форм колесного подборщика.

<a id="entry-3ed041a253ed44"></a>

### `picker_focus_circle`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый, когда фокусируется на круглой части селектора. Отображается *поверх* формы селектора, поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы форма селектора оставалась видимой. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-d110942ed060c4"></a>

### `picker_focus_rectangle`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый, когда сфокусирована прямоугольная часть селектора. Отображается *поверх* формы селектора, поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы форма селектора оставалась видимой. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-515131fbac2add"></a>

### `sample_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для старой части образца цвета, когда он сфокусирован. Отображается *поверх* образца, поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы гарантировать, что форма выбора остается видимой. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

## Сигналы

<a id="entry-b404898d1f783a"></a>

### `color_changed(color: Color)`

Излучается при изменении цвета.

<a id="entry-57eadfe93404e2"></a>

### `preset_added(color: Color)`

Выдается при добавлении пресета.

<a id="entry-386cfd19add69e"></a>

### `preset_removed(color: Color)`

Выдается при удалении предустановки.

## Константы и перечисления

<a id="entry-5369660f6400ec"></a>

### `MODE_RGB`

Значение `0` · Перечисление `ColorModeType`

Позволяет редактировать цвет с помощью ползунков Красный/Зеленый/Синий в цветовом пространстве sRGB.

<a id="entry-d4b886af7c0f3f"></a>

### `MODE_HSV`

Значение `1` · Перечисление `ColorModeType`

Позволяет редактировать цвет с помощью ползунков «Оттенок/Насыщенность/Значение».

<a id="entry-3fed67dc4efd86"></a>

### `MODE_RAW`

Значение `2` · Перечисление `ColorModeType`

**deprecated** Это заменяется на `MODE_LINEAR`.

<a id="entry-ed1205b2f1be84"></a>

### `MODE_LINEAR`

Значение `2` · Перечисление `ColorModeType`

Позволяет редактировать цвет с помощью ползунков Красный/Зеленый/Синий в линейном цветовом пространстве.

<a id="entry-7a5f4c67c61584"></a>

### `MODE_OKHSL`

Значение `3` · Перечисление `ColorModeType`

Позволяет редактировать цвет с помощью ползунков Hue/Saturation/Lightness.
OKHSL — это новое цветовое пространство, похожее на HSL, но лучше соответствующее восприятию за счет использования цветового пространства Oklab, которое разработано для простоты использования, при этом хорошо предсказывая воспринимаемую светлоту, цветность и оттенок.
[Цветовые пространства Okhsv и Okhsl](https://bottosson.github.io/posts/colorpicker/)

<a id="entry-0713cc21115b99"></a>

### `SHAPE_HSV_RECTANGLE`

Значение `0` · Перечисление `PickerShapeType`

Цветовая модель HSV — прямоугольное цветовое пространство.

<a id="entry-d5e4effab377f0"></a>

### `SHAPE_HSV_WHEEL`

Значение `1` · Перечисление `PickerShapeType`

Цветовая модель HSV — прямоугольное цветовое пространство с кругом.

<a id="entry-f28ff75f8f00a8"></a>

### `SHAPE_VHS_CIRCLE`

Значение `2` · Перечисление `PickerShapeType`

Круговое цветовое пространство HSV Color Model. Используйте Saturation в качестве радиуса.

<a id="entry-e28a00922afedc"></a>

### `SHAPE_OKHSL_CIRCLE`

Значение `3` · Перечисление `PickerShapeType`

Круговое цветовое пространство модели HSL OK Color.

<a id="entry-5b79522ed7f80a"></a>

### `SHAPE_NONE`

Значение `4` · Перечисление `PickerShapeType`

Форма цветового пространства и кнопка выбора формы скрыты. Невозможно выбрать из всплывающего окна форм.

<a id="entry-34610599f95309"></a>

### `SHAPE_OK_HS_RECTANGLE`

Значение `5` · Перечисление `PickerShapeType`

Цветовая модель OKHSL — прямоугольник с постоянной яркостью.

<a id="entry-4fed3ed1ed8e38"></a>

### `SHAPE_OK_HL_RECTANGLE`

Значение `6` · Перечисление `PickerShapeType`

Цветовая модель OKHSL — прямоугольник с постоянной насыщенностью.

## Дополнительные методы в дампе Windows

<a id="entry-bd169e003288bc"></a>

### `set_pick_color(color: Color) → void`

[color_picker.cpp, строка 358](../source/scene/f7fb6c2c4c5d4f.html#f9)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-439c694ce8f8bb"></a>

### `get_pick_color() → Color`

[color_picker.cpp, строка 864](../source/scene/f7fb6c2c4c5d4f.html#f42)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a52d4592164c54"></a>

### `set_deferred_mode(mode: bool) → void`

[color_picker.cpp, строка 1330](../source/scene/f7fb6c2c4c5d4f.html#f71)

Записывает значение свойства `deferred_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-884b00d1fa0033"></a>

### `is_deferred_mode() → bool`

[color_picker.cpp, строка 1334](../source/scene/f7fb6c2c4c5d4f.html#f72)

Возвращает значение свойства `deferred_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1074cc9d3cc05e"></a>

### `set_color_mode(color_mode: enum::ColorPicker.ColorModeType) → void`

[color_picker.cpp, строка 1261](../source/scene/f7fb6c2c4c5d4f.html#f67)

Записывает значение свойства `color_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dd41fbc8cd8f70"></a>

### `get_color_mode() → enum::ColorPicker.ColorModeType`

[color_picker.cpp, строка 1293](../source/scene/f7fb6c2c4c5d4f.html#f68)

Возвращает значение свойства `color_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a95df9e57381d7"></a>

### `set_edit_alpha(show: bool) → void`

[color_picker.cpp, строка 374](../source/scene/f7fb6c2c4c5d4f.html#f13)

Записывает значение свойства `edit_alpha`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f23f308ea05aa"></a>

### `is_editing_alpha() → bool`

[color_picker.cpp, строка 389](../source/scene/f7fb6c2c4c5d4f.html#f14)

Возвращает значение свойства `edit_alpha`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6cccee493e269b"></a>

### `set_edit_intensity(show: bool) → void`

[color_picker.cpp, строка 393](../source/scene/f7fb6c2c4c5d4f.html#f15)

Записывает значение свойства `edit_intensity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d3a4fbb047af09"></a>

### `is_editing_intensity() → bool`

[color_picker.cpp, строка 415](../source/scene/f7fb6c2c4c5d4f.html#f16)

Возвращает значение свойства `edit_intensity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f196117cf258a"></a>

### `set_can_add_swatches(enabled: bool) → void`

[color_picker.cpp, строка 1902](../source/scene/f7fb6c2c4c5d4f.html#f96)

Записывает значение свойства `can_add_swatches`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-987dbec95069f2"></a>

### `are_swatches_enabled() → bool`

[color_picker.cpp, строка 1916](../source/scene/f7fb6c2c4c5d4f.html#f97)

Возвращает значение свойства `can_add_swatches`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05508fa5340106"></a>

### `set_presets_visible(visible: bool) → void`

[color_picker.cpp, строка 1920](../source/scene/f7fb6c2c4c5d4f.html#f98)

Записывает значение свойства `presets_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7182a177852581"></a>

### `are_presets_visible() → bool`

[color_picker.cpp, строка 1928](../source/scene/f7fb6c2c4c5d4f.html#f99)

Возвращает значение свойства `presets_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c582bdf7cfecd"></a>

### `set_modes_visible(visible: bool) → void`

[color_picker.cpp, строка 1932](../source/scene/f7fb6c2c4c5d4f.html#f100)

Записывает значение свойства `color_modes_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3005ad926a647"></a>

### `are_modes_visible() → bool`

[color_picker.cpp, строка 1940](../source/scene/f7fb6c2c4c5d4f.html#f101)

Возвращает значение свойства `color_modes_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fddeb4c172165a"></a>

### `set_sampler_visible(visible: bool) → void`

[color_picker.cpp, строка 1944](../source/scene/f7fb6c2c4c5d4f.html#f102)

Записывает значение свойства `sampler_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bb09d09132c11"></a>

### `is_sampler_visible() → bool`

[color_picker.cpp, строка 1955](../source/scene/f7fb6c2c4c5d4f.html#f103)

Возвращает значение свойства `sampler_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-741a4d8481232f"></a>

### `set_sliders_visible(visible: bool) → void`

[color_picker.cpp, строка 1959](../source/scene/f7fb6c2c4c5d4f.html#f104)

Записывает значение свойства `sliders_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6c217b87f9eeeb"></a>

### `are_sliders_visible() → bool`

[color_picker.cpp, строка 1967](../source/scene/f7fb6c2c4c5d4f.html#f105)

Возвращает значение свойства `sliders_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5813e9818318e1"></a>

### `set_hex_visible(visible: bool) → void`

[color_picker.cpp, строка 1971](../source/scene/f7fb6c2c4c5d4f.html#f106)

Записывает значение свойства `hex_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cfb0c61b59a5ef"></a>

### `is_hex_visible() → bool`

[color_picker.cpp, строка 1979](../source/scene/f7fb6c2c4c5d4f.html#f107)

Возвращает значение свойства `hex_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-86b5ac3de9f2a7"></a>

### `set_picker_shape(shape: enum::ColorPicker.PickerShapeType) → void`

[color_picker.cpp, строка 872](../source/scene/f7fb6c2c4c5d4f.html#f44)

Записывает значение свойства `picker_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-423db9ad093e23"></a>

### `get_picker_shape() → enum::ColorPicker.PickerShapeType`

[color_picker.cpp, строка 898](../source/scene/f7fb6c2c4c5d4f.html#f45)

Возвращает значение свойства `picker_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/color_picker.cpp](../source/scene/f7fb6c2c4c5d4f.html)
- [scene/gui/color_picker.h](../source/scene/e8da0a24f3adf8.html)
