# OpenXRCompositionLayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRCompositionLayer.xml)

Родительский класс всех узлов композиционного слоя OpenXR.

Слои композиции позволяют отображать 2D-окна просмотра внутри гарнитуры с помощью XR-композитора с помощью специальных проекций, которые сохраняют свое качество. Это позволяет визуализировать чистый текст, сохраняя при этом исходное разрешение слоя.
**Примечание:** Если среда выполнения OpenXR не поддерживает заданный тип слоя композиции, можно сгенерировать резервную сетку с помощью [ViewportTexture](type-ViewportTexture.md), чтобы эмулировать слой композиции.

**experimental** 

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-14da9651cd5ccf"></a>

### `get_android_surface() → JavaObject`

[openxr_composition_layer.cpp, строка 660](../source/modules/fdf45610f09872.html#f54)

Возвращает [JavaObject](type-JavaObject.md), представляющий `android.view.Surface`, если `use_android_surface` включен и OpenXR создал поверхность. В противном случае будет возвращен `null`.
**Примечание:** Поверхность может быть создана только во время активного сеанса OpenXR. Таким образом, если `use_android_surface` включен вне сеанса OpenXR, она не будет создана, пока полностью не начнется новый сеанс.

<a id="entry-15e189d981f463"></a>

### `intersects_ray(origin: Vector3, direction: Vector3) → Vector2`

[openxr_composition_layer.cpp, строка 667](../source/modules/fdf45610f09872.html#f55)

Модификаторы `const`

Возвращает UV-координаты, где заданный луч пересекается со слоем композиции. `origin` и `direction` должны быть в глобальном пространстве.
Возвращает `Vector2(-1.0, -1.0)`, если луч не пересекается.

<a id="entry-d4731130377631"></a>

### `is_natively_supported() → bool`

[openxr_composition_layer.cpp, строка 471](../source/modules/fdf45610f09872.html#f27)

Модификаторы `const`

Возвращает `true`, если среда выполнения OpenXR изначально поддерживает этот тип слоя композиции.
**Примечание:** Это вернет точный результат только после начала сеанса OpenXR.

## Свойства

<a id="entry-81703254ad3475"></a>

### `alpha_blend`

Тип `bool` · Запись `set_alpha_blend` · Чтение `get_alpha_blend` · По умолчанию `false`

Позволяет смешивать слой с использованием его альфа-канала.
Можно комбинировать с `Viewport.transparent_bg`, чтобы придать слою прозрачный фон.

<a id="entry-1e4854b2520231"></a>

### `android_surface_size`

Тип `Vector2i` · Запись `set_android_surface_size` · Чтение `get_android_surface_size` · По умолчанию `Vector2i(1024, 1024)`

Размер создаваемой поверхности Android, если включен `use_android_surface`.

<a id="entry-d3ab2276c6e5cc"></a>

### `enable_hole_punch`

Тип `bool` · Запись `set_enable_hole_punch` · Чтение `get_enable_hole_punch` · По умолчанию `false`

Позволяет использовать технику, называемую «дырокол», которая позволяет размещать слой композиции за основным проекционным слоем (т. е. устанавливать `sort_order` на отрицательное значение), одновременно «пробивая дыру» через все, что визуализируется Godot, так что слой все еще виден. 
Это можно использовать для создания иллюзии того, что слой композиции существует в том же трехмерном пространстве, что и все, что визуализируется Godot, позволяя объектам казаться проходящими как позади, так и перед слоем композиции.

<a id="entry-f2b6095d5c3615"></a>

### `eye_visibility`

Тип `int` · Запись `set_eye_visibility` · Чтение `get_eye_visibility` · Перечисление `OpenXRCompositionLayer.EyeVisibility` · По умолчанию `0`

Глаз(а), для которого(ых) виден(ы) слой композиции.
**Примечание:** Не все типы слоев композиции или среды выполнения поддерживают ограничение видимости одним глазом.

<a id="entry-26c994257fe625"></a>

### `layer_viewport`

Тип `SubViewport` · Запись `set_layer_viewport` · Чтение `get_layer_viewport`

[SubViewport](type-SubViewport.md) для рендеринга на слое композиции.

<a id="entry-5f1b3ba5eb59c0"></a>

### `protected_content`

Тип `bool` · Запись `set_protected_content` · Чтение `is_protected_content` · По умолчанию `false`

Если эта функция включена, цепочка обмена OpenXR будет создана с флагом `XR_SWAPCHAIN_CREATE_PROTECTED_CONTENT_BIT`, который защитит её содержимое от доступа процессора.
При использовании с Android Surface это может позволить отображать контент с DRM-защитой и вступит в силу только при первом создании Surface; последующие изменения этого свойства не будут иметь никакого эффекта.

<a id="entry-d83e1736e97464"></a>

### `sort_order`

Тип `int` · Запись `set_sort_order` · Чтение `get_sort_order` · По умолчанию `1`

Порядок сортировки для этого слоя композиции. Более высокие числа будут показаны перед более низкими числами.
**Примечание:** Это не будет иметь никакого эффекта, если используется резервная сетка.

<a id="entry-e8d173cf7beb0c"></a>

### `swapchain_state_alpha_swizzle`

Тип `int` · Запись `set_alpha_swizzle` · Чтение `get_alpha_swizzle` · Перечисление `OpenXRCompositionLayer.Swizzle` · По умолчанию `3`

Значение swizzle для альфа-канала состояния swapchain.
**Примечание:** Это свойство влияет только на устройства, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-24a529373494e1"></a>

### `swapchain_state_blue_swizzle`

Тип `int` · Запись `set_blue_swizzle` · Чтение `get_blue_swizzle` · Перечисление `OpenXRCompositionLayer.Swizzle` · По умолчанию `2`

Значение swizzle для синего канала состояния swapchain.
**Примечание:** Это свойство влияет только на устройства, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-e64ff3128c1a56"></a>

### `swapchain_state_border_color`

Тип `Color` · Запись `set_border_color` · Чтение `get_border_color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет границы состояния цепочки обмена, который используется, когда режим переноса привязывается к границе.
**Примечание:** Это свойство действует только на устройствах, поддерживающих расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-67c97f3b4f163d"></a>

### `swapchain_state_green_swizzle`

Тип `int` · Запись `set_green_swizzle` · Чтение `get_green_swizzle` · Перечисление `OpenXRCompositionLayer.Swizzle` · По умолчанию `1`

Значение swizzle для зеленого канала состояния swapchain.
**Примечание:** Это свойство влияет только на устройства, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-d2174df7a87602"></a>

### `swapchain_state_horizontal_wrap`

Тип `int` · Запись `set_horizontal_wrap` · Чтение `get_horizontal_wrap` · Перечисление `OpenXRCompositionLayer.Wrap` · По умолчанию `0`

Режим горизонтального переноса состояния цепочки обмена.
**Примечание:** Это свойство действует только на устройствах, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-d3875f2563a2b2"></a>

### `swapchain_state_mag_filter`

Тип `int` · Запись `set_mag_filter` · Чтение `get_mag_filter` · Перечисление `OpenXRCompositionLayer.Filter` · По умолчанию `1`

Фильтр увеличения состояния цепочки обмена.
**Примечание:** Это свойство действует только на устройствах, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-47baf6d87f45e9"></a>

### `swapchain_state_max_anisotropy`

Тип `float` · Запись `set_max_anisotropy` · Чтение `get_max_anisotropy` · По умолчанию `1.0`

Максимальная анизотропия состояния swapchain.
**Примечание:** Это свойство влияет только на устройства, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-7a2b40e606b57c"></a>

### `swapchain_state_min_filter`

Тип `int` · Запись `set_min_filter` · Чтение `get_min_filter` · Перечисление `OpenXRCompositionLayer.Filter` · По умолчанию `1`

Фильтр минификации состояния swapchain.
**Примечание:** Это свойство действует только на устройствах, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-84b7af315873a0"></a>

### `swapchain_state_mipmap_mode`

Тип `int` · Запись `set_mipmap_mode` · Чтение `get_mipmap_mode` · Перечисление `OpenXRCompositionLayer.MipmapMode` · По умолчанию `2`

Режим mipmap состояния swapchain.
**Примечание:** Это свойство действует только на устройствах, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-45d266a011c29d"></a>

### `swapchain_state_red_swizzle`

Тип `int` · Запись `set_red_swizzle` · Чтение `get_red_swizzle` · Перечисление `OpenXRCompositionLayer.Swizzle` · По умолчанию `0`

Значение swizzle для красного канала состояния swapchain.
**Примечание:** Это свойство влияет только на устройства, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-688d02fc20217d"></a>

### `swapchain_state_vertical_wrap`

Тип `int` · Запись `set_vertical_wrap` · Чтение `get_vertical_wrap` · Перечисление `OpenXRCompositionLayer.Wrap` · По умолчанию `0`

Режим вертикального переноса состояния цепочки обмена.
**Примечание:** Это свойство действует только на устройствах, которые поддерживают расширения OpenXR XR_FB_swapchain_update_state OpenGLES/Vulkan.

<a id="entry-6461364cbde9e3"></a>

### `use_android_surface`

Тип `bool` · Запись `set_use_android_surface` · Чтение `get_use_android_surface` · По умолчанию `false`

Если включено, будет создана поверхность Android (с размерами из `android_surface_size`), которая предоставит 2D-контент для слоя композиции, а не будет использовать `layer_viewport`.
См. `get_android_surface` для получения информации о том, как получить поверхность, чтобы ваше приложение могло рисовать на ней.
**Примечание:** Это будет работать только в сборках Android.

## Константы и перечисления

<a id="entry-b198225e6f2691"></a>

### `FILTER_NEAREST`

Значение `0` · Перечисление `Filter`

При выборке текстуры следует выполнять фильтрацию ближайшего соседа.

<a id="entry-870f326d04db5b"></a>

### `FILTER_LINEAR`

Значение `1` · Перечисление `Filter`

Выполняйте линейную фильтрацию при выборке текстуры.

<a id="entry-3a246a8a1c83a1"></a>

### `FILTER_CUBIC`

Значение `2` · Перечисление `Filter`

При выборке текстуры выполняйте кубическую фильтрацию.

<a id="entry-7ab1ef6e2ce246"></a>

### `MIPMAP_MODE_DISABLED`

Значение `0` · Перечисление `MipmapMode`

Отключить MIP-текстурирование.
**Примечание:** MIP-текстурирование можно отключить только в режиме совместимости.

<a id="entry-18f22d147e84ca"></a>

### `MIPMAP_MODE_NEAREST`

Значение `1` · Перечисление `MipmapMode`

Используйте mipmap ближайшего разрешения.

<a id="entry-de281d5a351bcc"></a>

### `MIPMAP_MODE_LINEAR`

Значение `2` · Перечисление `MipmapMode`

Использовать линейную интерполяцию двух MIP-карт ближайшего разрешения.

<a id="entry-45c0aff2ac7dfc"></a>

### `WRAP_CLAMP_TO_BORDER`

Значение `0` · Перечисление `Wrap`

Закрепите текстуру по указанному цвету границы.

<a id="entry-0ab3be053a014f"></a>

### `WRAP_CLAMP_TO_EDGE`

Значение `1` · Перечисление `Wrap`

Закрепите текстуру по цвету ее кромки.

<a id="entry-e16c58c8a69fac"></a>

### `WRAP_REPEAT`

Значение `2` · Перечисление `Wrap`

Повторяйте текстуру бесконечно.

<a id="entry-b92ebf6ef423b4"></a>

### `WRAP_MIRRORED_REPEAT`

Значение `3` · Перечисление `Wrap`

Повторяйте текстуру бесконечно, зеркально отображая ее при каждом повторе.

<a id="entry-2101d1920e53a7"></a>

### `WRAP_MIRROR_CLAMP_TO_EDGE`

Значение `4` · Перечисление `Wrap`

Отразите текстуру один раз, а затем прикрепите её к цвету края.
**Примечание:** Этот режим обтекания недоступен в рендере совместимости.

<a id="entry-fa83a04538a5b3"></a>

### `SWIZZLE_RED`

Значение `0` · Перечисление `Swizzle`

Сопоставляет цветовой канал со значением красного канала.

<a id="entry-ad70f42bbff54f"></a>

### `SWIZZLE_GREEN`

Значение `1` · Перечисление `Swizzle`

Сопоставляет цветовой канал со значением зеленого канала.

<a id="entry-64ea792ec59a1d"></a>

### `SWIZZLE_BLUE`

Значение `2` · Перечисление `Swizzle`

Сопоставляет цветовой канал со значением синего канала.

<a id="entry-28ffe3126a7d09"></a>

### `SWIZZLE_ALPHA`

Значение `3` · Перечисление `Swizzle`

Сопоставляет цветовой канал со значением альфа-канала.

<a id="entry-30f778573bbdad"></a>

### `SWIZZLE_ZERO`

Значение `4` · Перечисление `Swizzle`

Сопоставляет цветовой канал со значением ноль.

<a id="entry-15f5bc25b74c55"></a>

### `SWIZZLE_ONE`

Значение `5` · Перечисление `Swizzle`

Сопоставляет цветовой канал со значением единицы.

<a id="entry-3d036e32deaf55"></a>

### `EYE_VISIBILITY_BOTH`

Значение `0` · Перечисление `EyeVisibility`

Этот слой виден как левому, так и правому глазу.

<a id="entry-b6cf15f485e28c"></a>

### `EYE_VISIBILITY_LEFT`

Значение `1` · Перечисление `EyeVisibility`

Этот слой виден только левому глазу.

<a id="entry-c11dbe0747898c"></a>

### `EYE_VISIBILITY_RIGHT`

Значение `2` · Перечисление `EyeVisibility`

Этот слой виден только правому глазу.

## Дополнительные методы в дампе Windows

<a id="entry-30da88db92906e"></a>

### `set_layer_viewport(viewport: SubViewport) → void`

[openxr_composition_layer.cpp, строка 331](../source/modules/fdf45610f09872.html#f15)

Записывает значение свойства `layer_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ce242c9403976"></a>

### `get_layer_viewport() → SubViewport`

[openxr_composition_layer.cpp, строка 418](../source/modules/fdf45610f09872.html#f20)

Возвращает значение свойства `layer_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b99b8d8eb7a131"></a>

### `set_use_android_surface(enable: bool) → void`

[openxr_composition_layer.cpp, строка 374](../source/modules/fdf45610f09872.html#f16)

Записывает значение свойства `use_android_surface`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a741595d4b6305"></a>

### `get_use_android_surface() → bool`

[openxr_composition_layer.cpp, строка 399](../source/modules/fdf45610f09872.html#f17)

Возвращает значение свойства `use_android_surface`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cab7568f44bca1"></a>

### `set_android_surface_size(size: Vector2i) → void`

[openxr_composition_layer.cpp, строка 403](../source/modules/fdf45610f09872.html#f18)

Записывает значение свойства `android_surface_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d3166aad5a01c2"></a>

### `get_android_surface_size() → Vector2i`

[openxr_composition_layer.cpp, строка 414](../source/modules/fdf45610f09872.html#f19)

Возвращает значение свойства `android_surface_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2fbfd8b8632725"></a>

### `set_enable_hole_punch(enable: bool) → void`

[openxr_composition_layer.cpp, строка 422](../source/modules/fdf45610f09872.html#f21)

Записывает значение свойства `enable_hole_punch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82afbf523d17d4"></a>

### `get_enable_hole_punch() → bool`

[openxr_composition_layer.cpp, строка 441](../source/modules/fdf45610f09872.html#f22)

Возвращает значение свойства `enable_hole_punch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75f7c027a746ab"></a>

### `set_sort_order(order: int) → void`

[openxr_composition_layer.cpp, строка 445](../source/modules/fdf45610f09872.html#f23)

Записывает значение свойства `sort_order`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d832d509f4ac61"></a>

### `get_sort_order() → int`

[openxr_composition_layer.cpp, строка 453](../source/modules/fdf45610f09872.html#f24)

Возвращает значение свойства `sort_order`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c10140db584e78"></a>

### `set_alpha_blend(enabled: bool) → void`

[openxr_composition_layer.cpp, строка 457](../source/modules/fdf45610f09872.html#f25)

Записывает значение свойства `alpha_blend`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-954d8eaa135526"></a>

### `get_alpha_blend() → bool`

[openxr_composition_layer.cpp, строка 467](../source/modules/fdf45610f09872.html#f26)

Возвращает значение свойства `alpha_blend`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-918df0ca107544"></a>

### `is_protected_content() → bool`

[openxr_composition_layer.cpp, строка 488](../source/modules/fdf45610f09872.html#f29)

Возвращает значение свойства `protected_content`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eeb50ef477b34b"></a>

### `set_protected_content(protected_content: bool) → void`

[openxr_composition_layer.cpp, строка 478](../source/modules/fdf45610f09872.html#f28)

Записывает значение свойства `protected_content`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abba6f210f60a8"></a>

### `set_min_filter(mode: enum::OpenXRCompositionLayer.Filter) → void`

[openxr_composition_layer.cpp, строка 492](../source/modules/fdf45610f09872.html#f30)

Записывает значение свойства `swapchain_state_min_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef00c3a71921ed"></a>

### `get_min_filter() → enum::OpenXRCompositionLayer.Filter`

[openxr_composition_layer.cpp, строка 502](../source/modules/fdf45610f09872.html#f31)

Возвращает значение свойства `swapchain_state_min_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b5acd6e9fa3c72"></a>

### `set_mag_filter(mode: enum::OpenXRCompositionLayer.Filter) → void`

[openxr_composition_layer.cpp, строка 506](../source/modules/fdf45610f09872.html#f32)

Записывает значение свойства `swapchain_state_mag_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f3021ca87bc45"></a>

### `get_mag_filter() → enum::OpenXRCompositionLayer.Filter`

[openxr_composition_layer.cpp, строка 516](../source/modules/fdf45610f09872.html#f33)

Возвращает значение свойства `swapchain_state_mag_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0a276652274eb8"></a>

### `set_mipmap_mode(mode: enum::OpenXRCompositionLayer.MipmapMode) → void`

[openxr_composition_layer.cpp, строка 520](../source/modules/fdf45610f09872.html#f34)

Записывает значение свойства `swapchain_state_mipmap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e0a0d70970d14"></a>

### `get_mipmap_mode() → enum::OpenXRCompositionLayer.MipmapMode`

[openxr_composition_layer.cpp, строка 530](../source/modules/fdf45610f09872.html#f35)

Возвращает значение свойства `swapchain_state_mipmap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a28aeda77aa235"></a>

### `set_horizontal_wrap(mode: enum::OpenXRCompositionLayer.Wrap) → void`

[openxr_composition_layer.cpp, строка 534](../source/modules/fdf45610f09872.html#f36)

Записывает значение свойства `swapchain_state_horizontal_wrap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8483229e394080"></a>

### `get_horizontal_wrap() → enum::OpenXRCompositionLayer.Wrap`

[openxr_composition_layer.cpp, строка 544](../source/modules/fdf45610f09872.html#f37)

Возвращает значение свойства `swapchain_state_horizontal_wrap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6e78bf613b121"></a>

### `set_vertical_wrap(mode: enum::OpenXRCompositionLayer.Wrap) → void`

[openxr_composition_layer.cpp, строка 548](../source/modules/fdf45610f09872.html#f38)

Записывает значение свойства `swapchain_state_vertical_wrap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48b094aab2bd0e"></a>

### `get_vertical_wrap() → enum::OpenXRCompositionLayer.Wrap`

[openxr_composition_layer.cpp, строка 558](../source/modules/fdf45610f09872.html#f39)

Возвращает значение свойства `swapchain_state_vertical_wrap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc448ea2a2a94"></a>

### `set_red_swizzle(mode: enum::OpenXRCompositionLayer.Swizzle) → void`

[openxr_composition_layer.cpp, строка 562](../source/modules/fdf45610f09872.html#f40)

Записывает значение свойства `swapchain_state_red_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aecc7f8c3901df"></a>

### `get_red_swizzle() → enum::OpenXRCompositionLayer.Swizzle`

[openxr_composition_layer.cpp, строка 572](../source/modules/fdf45610f09872.html#f41)

Возвращает значение свойства `swapchain_state_red_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-04fd21d0b4f14e"></a>

### `set_green_swizzle(mode: enum::OpenXRCompositionLayer.Swizzle) → void`

[openxr_composition_layer.cpp, строка 576](../source/modules/fdf45610f09872.html#f42)

Записывает значение свойства `swapchain_state_green_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f918c1f43f2803"></a>

### `get_green_swizzle() → enum::OpenXRCompositionLayer.Swizzle`

[openxr_composition_layer.cpp, строка 586](../source/modules/fdf45610f09872.html#f43)

Возвращает значение свойства `swapchain_state_green_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-54f3adb8f5eed4"></a>

### `set_blue_swizzle(mode: enum::OpenXRCompositionLayer.Swizzle) → void`

[openxr_composition_layer.cpp, строка 590](../source/modules/fdf45610f09872.html#f44)

Записывает значение свойства `swapchain_state_blue_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afb315aa365f55"></a>

### `get_blue_swizzle() → enum::OpenXRCompositionLayer.Swizzle`

[openxr_composition_layer.cpp, строка 600](../source/modules/fdf45610f09872.html#f45)

Возвращает значение свойства `swapchain_state_blue_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fff0e3988428a3"></a>

### `set_alpha_swizzle(mode: enum::OpenXRCompositionLayer.Swizzle) → void`

[openxr_composition_layer.cpp, строка 604](../source/modules/fdf45610f09872.html#f46)

Записывает значение свойства `swapchain_state_alpha_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-76e249fdfffba0"></a>

### `get_alpha_swizzle() → enum::OpenXRCompositionLayer.Swizzle`

[openxr_composition_layer.cpp, строка 614](../source/modules/fdf45610f09872.html#f47)

Возвращает значение свойства `swapchain_state_alpha_swizzle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fccd57cfbe1fd0"></a>

### `set_max_anisotropy(value: float) → void`

[openxr_composition_layer.cpp, строка 618](../source/modules/fdf45610f09872.html#f48)

Записывает значение свойства `swapchain_state_max_anisotropy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b1b99f28e3518"></a>

### `get_max_anisotropy() → float`

[openxr_composition_layer.cpp, строка 628](../source/modules/fdf45610f09872.html#f49)

Возвращает значение свойства `swapchain_state_max_anisotropy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4c4832a008ad1"></a>

### `set_border_color(color: Color) → void`

[openxr_composition_layer.cpp, строка 632](../source/modules/fdf45610f09872.html#f50)

Записывает значение свойства `swapchain_state_border_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bf2205a788599"></a>

### `get_border_color() → Color`

[openxr_composition_layer.cpp, строка 642](../source/modules/fdf45610f09872.html#f51)

Возвращает значение свойства `swapchain_state_border_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0273c9a369109c"></a>

### `set_eye_visibility(eye_visibility: enum::OpenXRCompositionLayer.EyeVisibility) → void`

[openxr_composition_layer.cpp, строка 646](../source/modules/fdf45610f09872.html#f52)

Записывает значение свойства `eye_visibility`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0406384c2358e"></a>

### `get_eye_visibility() → enum::OpenXRCompositionLayer.EyeVisibility`

[openxr_composition_layer.cpp, строка 656](../source/modules/fdf45610f09872.html#f53)

Возвращает значение свойства `eye_visibility`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/scene/openxr_composition_layer.cpp](../source/modules/fdf45610f09872.html)
