# VisualShaderNodeColorFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeColorFunc.xml)

Функция [Color](type-Color.md), которая будет использоваться в графе визуального шейдера.

Принять [Color](type-Color.md) на входной порт и преобразовать его в соответствии с `function`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeColorFunc.Function` · По умолчанию `0`

Функция, применяемая к входному цвету.

## Константы и перечисления

<a id="entry-77dc6dd3752397"></a>

### `FUNC_GRAYSCALE`

Значение `0` · Перечисление `Function`

Преобразует цвет в оттенки серого, используя следующую формулу:


```
vec3 c = input;
float max1 = max(c.r, c.g);
float max2 = max(max1, c.b);
float max3 = max(max1, max2);
return vec3(max3, max3, max3);
```

<a id="entry-1a50ff7d9300cf"></a>

### `FUNC_HSV2RGB`

Значение `1` · Перечисление `Function`

Конвертирует вектор HSV в RGB эквивалент.

<a id="entry-27427ae226ba76"></a>

### `FUNC_RGB2HSV`

Значение `2` · Перечисление `Function`

Конвертирует вектор RGB в HSV эквивалент.

<a id="entry-bd4042bced7a65"></a>

### `FUNC_SEPIA`

Значение `3` · Перечисление `Function`

Применяет эффект сепии, используя следующую формулу:


```
vec3 c = input;
float r = (c.r * 0.393) + (c.g * 0.769) + (c.b * 0.189);
float g = (c.r * 0.349) + (c.g * 0.686) + (c.b * 0.168);
float b = (c.r * 0.272) + (c.g * 0.534) + (c.b * 0.131);
return vec3(r, g, b);
```

<a id="entry-0f0906e7368542"></a>

### `FUNC_LINEAR_TO_SRGB`

Значение `4` · Перечисление `Function`

Преобразует цвет из линейного кодирования в нелинейное кодирование sRGB, используя следующую формулу:


```
const vec3 a = vec3(0.055f);
return mix((vec3(1.0f) + a) * pow(c.rgb, vec3(1.0f / 2.4f)) - a, 12.92f * c.rgb, lessThan(c.rgb, vec3(0.0031308f)));
```


Средство отображения совместимости использует более простую формулу, которая может приводить к неопределенному поведению при отрицательных входных значениях:


```
vec3 c = input;
return max(vec3(1.055) * pow(c, vec3(0.416666667)) - vec3(0.055), vec3(0.0));
```

<a id="entry-ad78f48c4fd129"></a>

### `FUNC_SRGB_TO_LINEAR`

Значение `5` · Перечисление `Function`

Преобразует цвет из нелинейного кодирования sRGB в линейное кодирование, используя следующую формулу:


```
vec3 c = input;
return mix(pow((c.rgb + vec3(0.055)) * (1.0 / (1.0 + 0.055)), vec3(2.4)), c.rgb * (1.0 / 12.92), lessThan(c.rgb, vec3(0.04045)));
```


Средство отображения совместимости использует более простую формулу, которая плохо работает с отрицательными входными значениями:


```
vec3 c = input;
return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878);
```

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `6` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-416ba3ba982bc7"></a>

### `set_function(func: enum::VisualShaderNodeColorFunc.Function) → void`

[visual_shader_nodes.cpp, строка 3291](../source/modules/da1c5bf4357422.html#f417)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-69bc585f1895a5"></a>

### `get_function() → enum::VisualShaderNodeColorFunc.Function`

[visual_shader_nodes.cpp, строка 3300](../source/modules/da1c5bf4357422.html#f418)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
