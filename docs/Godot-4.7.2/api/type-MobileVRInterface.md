# MobileVRInterface

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRInterface](type-XRInterface.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mobile_vr/doc_classes/MobileVRInterface.xml)

Стандартная реализация мобильной виртуальной реальности.

Это общая реализация мобильной VR, где вам нужно предоставить данные о телефоне и используемом HMD. Она не опирается на какой-либо существующий фреймворк. Это самый базовый интерфейс, который у нас есть. Для наилучшего эффекта вам нужен мобильный телефон с гироскопом и акселерометром.
Обратите внимание, что даже если нет позиционного отслеживания, камера будет считать, что гарнитура находится на высоте 1,85 метра. Вы можете изменить это, установив `eye_height`.
Инициализировать этот интерфейс можно следующим образом:


```
var interface = XRServer.find_interface("Native mobile")
if interface and interface.initialize():
	get_viewport().use_xr = true
```


**Примечание:** Для Android должны быть включены `ProjectSettings.input_devices/sensors/enable_accelerometer`, `ProjectSettings.input_devices/sensors/enable_gravity`, `ProjectSettings.input_devices/sensors/enable_gyroscope` и `ProjectSettings.input_devices/sensors/enable_magnetometer`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9ea7774227cdc5"></a>

### `display_to_lens`

Тип `float` · Запись `set_display_to_lens` · Чтение `get_display_to_lens` · По умолчанию `4.0`

Расстояние между дисплеем и линзами внутри устройства в сантиметрах.

<a id="entry-3569b0db400034"></a>

### `display_width`

Тип `float` · Запись `set_display_width` · Чтение `get_display_width` · По умолчанию `14.5`

Ширина дисплея в сантиметрах.

<a id="entry-8d1fab23bceba5"></a>

### `eye_height`

Тип `float` · Запись `set_eye_height` · Чтение `get_eye_height` · По умолчанию `1.85`

Высота, на которой расположена камера по отношению к земле (т. е. узел [XROrigin3D](type-XROrigin3D.md)).

<a id="entry-581fe0f84814cd"></a>

### `iod`

Тип `float` · Запись `set_iod` · Чтение `get_iod` · По умолчанию `6.0`

Межзрачковое расстояние, также известное как межзрачковое расстояние. Расстояние между зрачками левого и правого глаза.

<a id="entry-99f52c8a1d093e"></a>

### `k1`

Тип `float` · Запись `set_k1` · Чтение `get_k1` · По умолчанию `0.215`

Коэффициент линзы k1 — одна из двух констант, определяющих силу используемой линзы и напрямую влияющих на эффект искажения линзы.

<a id="entry-a318363affb50a"></a>

### `k2`

Тип `float` · Запись `set_k2` · Чтение `get_k2` · По умолчанию `0.215`

Коэффициент линзы k2, см. k1.

<a id="entry-1d5c35f262e624"></a>

### `offset_rect`

Тип `Rect2` · Запись `set_offset_rect` · Чтение `get_offset_rect` · По умолчанию `Rect2(0, 0, 1, 1)`

Установите смещение прямоугольника относительно области, которая визуализируется. Длина 1 представляет всю область визуализации на этой оси.

<a id="entry-fd1bb9447e319a"></a>

### `oversample`

Тип `float` · Запись `set_oversample` · Чтение `get_oversample` · По умолчанию `1.5`

Настройка передискретизации. Из-за искажения объектива нам приходится визуализировать наши буферы с более высоким разрешением, чем может изначально обработать экран. Значение между 1,5 и 2,0 часто дает хорошие результаты, но за счет производительности.

<a id="entry-ef9a90ba88e8c2"></a>

### `vrs_min_radius`

Тип `float` · Запись `set_vrs_min_radius` · Чтение `get_vrs_min_radius` · По умолчанию `20.0`

Минимальный радиус вокруг точки фокусировки, где гарантируется полное качество, если VRS используется как процент от размера экрана.
**Примечание:** Только для Mobile и Forward+ рендереров. Требуется, чтобы `Viewport.vrs_mode` был установлен на `Viewport.VRS_XR`.

<a id="entry-dd1e791f855697"></a>

### `vrs_strength`

Тип `float` · Запись `set_vrs_strength` · Чтение `get_vrs_strength` · По умолчанию `1.0`

Сила, используемая для расчета карты плотности VRS. Чем больше это значение, тем заметнее VRS. Это повышает производительность за счет качества.
**Примечание:** Только для Mobile и Forward+ рендереров. Требуется, чтобы `Viewport.vrs_mode` был установлен на `Viewport.VRS_XR`.

<a id="entry-85c49ab4418a6f"></a>

### `xr_play_area_mode`

Тип `int` · Запись `set_play_area_mode` · Чтение `get_play_area_mode` · Переопределяет `XRInterface` · Перечисление `XRInterface.PlayAreaMode` · По умолчанию `1`

Свойство унаследовано от [XRInterface](type-XRInterface.md). Здесь приведено значение для MobileVRInterface.

Режим игровой зоны для этого интерфейса.

## Дополнительные методы в дампе Windows

<a id="entry-f08c6e8ad6f2cc"></a>

### `set_eye_height(eye_height: float) → void`

[mobile_vr_interface.cpp, строка 265](../source/modules/5a27f2c82ef346.html#f6)

Записывает значение свойства `eye_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c85a261ec6b031"></a>

### `get_eye_height() → float`

[mobile_vr_interface.cpp, строка 269](../source/modules/5a27f2c82ef346.html#f7)

Возвращает значение свойства `eye_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f4e1bfc4460ed4"></a>

### `set_iod(iod: float) → void`

[mobile_vr_interface.cpp, строка 281](../source/modules/5a27f2c82ef346.html#f10)

Записывает значение свойства `iod`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cb07d1ab757224"></a>

### `get_iod() → float`

[mobile_vr_interface.cpp, строка 285](../source/modules/5a27f2c82ef346.html#f11)

Возвращает значение свойства `iod`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ae37972e05ba25"></a>

### `set_display_width(display_width: float) → void`

[mobile_vr_interface.cpp, строка 289](../source/modules/5a27f2c82ef346.html#f12)

Записывает значение свойства `display_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0454072a8fd3a3"></a>

### `get_display_width() → float`

[mobile_vr_interface.cpp, строка 293](../source/modules/5a27f2c82ef346.html#f13)

Возвращает значение свойства `display_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d99cecada295a7"></a>

### `set_display_to_lens(display_to_lens: float) → void`

[mobile_vr_interface.cpp, строка 297](../source/modules/5a27f2c82ef346.html#f14)

Записывает значение свойства `display_to_lens`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee233be929b0fd"></a>

### `get_display_to_lens() → float`

[mobile_vr_interface.cpp, строка 301](../source/modules/5a27f2c82ef346.html#f15)

Возвращает значение свойства `display_to_lens`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fdd3f119398ee1"></a>

### `set_offset_rect(offset_rect: Rect2) → void`

[mobile_vr_interface.cpp, строка 273](../source/modules/5a27f2c82ef346.html#f8)

Записывает значение свойства `offset_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5b540197800703"></a>

### `get_offset_rect() → Rect2`

[mobile_vr_interface.cpp, строка 277](../source/modules/5a27f2c82ef346.html#f9)

Возвращает значение свойства `offset_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-91656f08796672"></a>

### `set_oversample(oversample: float) → void`

[mobile_vr_interface.cpp, строка 305](../source/modules/5a27f2c82ef346.html#f16)

Записывает значение свойства `oversample`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2960c522cefe9f"></a>

### `get_oversample() → float`

[mobile_vr_interface.cpp, строка 309](../source/modules/5a27f2c82ef346.html#f17)

Возвращает значение свойства `oversample`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-caa48248db8271"></a>

### `set_k1(k: float) → void`

[mobile_vr_interface.cpp, строка 313](../source/modules/5a27f2c82ef346.html#f18)

Записывает значение свойства `k1`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dcafd89fe1666"></a>

### `get_k1() → float`

[mobile_vr_interface.cpp, строка 317](../source/modules/5a27f2c82ef346.html#f19)

Возвращает значение свойства `k1`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-401ac4bb9c2e83"></a>

### `set_k2(k: float) → void`

[mobile_vr_interface.cpp, строка 321](../source/modules/5a27f2c82ef346.html#f20)

Записывает значение свойства `k2`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d728f6905cab"></a>

### `get_k2() → float`

[mobile_vr_interface.cpp, строка 325](../source/modules/5a27f2c82ef346.html#f21)

Возвращает значение свойства `k2`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66275f5e8e2af4"></a>

### `get_vrs_min_radius() → float`

[mobile_vr_interface.cpp, строка 329](../source/modules/5a27f2c82ef346.html#f22)

Возвращает значение свойства `vrs_min_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1648288a9791ea"></a>

### `set_vrs_min_radius(radius: float) → void`

[mobile_vr_interface.cpp, строка 333](../source/modules/5a27f2c82ef346.html#f23)

Записывает значение свойства `vrs_min_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f32f4a70714844"></a>

### `get_vrs_strength() → float`

[mobile_vr_interface.cpp, строка 337](../source/modules/5a27f2c82ef346.html#f24)

Возвращает значение свойства `vrs_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ac880d94e886d"></a>

### `set_vrs_strength(strength: float) → void`

[mobile_vr_interface.cpp, строка 341](../source/modules/5a27f2c82ef346.html#f25)

Записывает значение свойства `vrs_strength`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/mobile_vr/mobile_vr_interface.cpp](../source/modules/5a27f2c82ef346.html)
- [modules/mobile_vr/mobile_vr_interface.h](../source/modules/81418a8e175024.html)
