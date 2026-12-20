# VisualShaderNodeVectorFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeVectorBase](type-VisualShaderNodeVectorBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVectorFunc.xml)

Векторная функция, используемая в графе визуального шейдера.

Узел визуального шейдера, способный выполнять различные функции с использованием векторов.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeVectorFunc.Function` · По умолчанию `0`

Функция, которая должна быть выполнена.

## Константы и перечисления

<a id="entry-ec86139f6ead3d"></a>

### `FUNC_NORMALIZE`

Значение `0` · Перечисление `Function`

Нормализует вектор так, чтобы он имел длину `1`, но указывал в том же направлении.

<a id="entry-22fb220fcccfe8"></a>

### `FUNC_SATURATE`

Значение `1` · Перечисление `Function`

Фиксирует значение между `0.0` и `1.0`.

<a id="entry-5f396724a7c80f"></a>

### `FUNC_NEGATE`

Значение `2` · Перечисление `Function`

Возвращает значение, противоположное параметру.

<a id="entry-825982d3854097"></a>

### `FUNC_RECIPROCAL`

Значение `3` · Перечисление `Function`

Возвращает `1/вектор`.

<a id="entry-392b270b15c963"></a>

### `FUNC_ABS`

Значение `4` · Перечисление `Function`

Возвращает абсолютное значение параметра.

<a id="entry-32d2379e47faef"></a>

### `FUNC_ACOS`

Значение `5` · Перечисление `Function`

Возвращает арккосинус параметра.

<a id="entry-92c1016ab4f066"></a>

### `FUNC_ACOSH`

Значение `6` · Перечисление `Function`

Возвращает обратный гиперболический косинус параметра.

<a id="entry-4f055a0841e5dc"></a>

### `FUNC_ASIN`

Значение `7` · Перечисление `Function`

Возвращает арксинус параметра.

<a id="entry-60934e4567471b"></a>

### `FUNC_ASINH`

Значение `8` · Перечисление `Function`

Возвращает обратный гиперболический синус параметра.

<a id="entry-5993d3d7cccd3c"></a>

### `FUNC_ATAN`

Значение `9` · Перечисление `Function`

Возвращает арктангенс параметра.

<a id="entry-1d9f9f8ae16d20"></a>

### `FUNC_ATANH`

Значение `10` · Перечисление `Function`

Возвращает обратный гиперболический тангенс параметра.

<a id="entry-10a2b31429212c"></a>

### `FUNC_CEIL`

Значение `11` · Перечисление `Function`

Находит ближайшее целое, которое больше или равно параметра.

<a id="entry-ca419abaf40a4d"></a>

### `FUNC_COS`

Значение `12` · Перечисление `Function`

Возвращает косинус параметра.

<a id="entry-1b98652a2474c5"></a>

### `FUNC_COSH`

Значение `13` · Перечисление `Function`

Возвращает гиперболический косинус параметра.

<a id="entry-e479d1091ac393"></a>

### `FUNC_DEGREES`

Значение `14` · Перечисление `Function`

Переводит значение из радиан в градусы.

<a id="entry-8c6357cb7e1b1f"></a>

### `FUNC_EXP`

Значение `15` · Перечисление `Function`

Экспонента с основанием e.

<a id="entry-50006f5144926d"></a>

### `FUNC_EXP2`

Значение `16` · Перечисление `Function`

Экспонента с основанием 2.

<a id="entry-e555e7a73bf4ab"></a>

### `FUNC_FLOOR`

Значение `17` · Перечисление `Function`

Находит ближайшее целое, меньшее или равное аргументу.

<a id="entry-a471c25a805f7f"></a>

### `FUNC_FRACT`

Значение `18` · Перечисление `Function`

Вычисляет дробную часть аргумента.

<a id="entry-aa67e53ce8187f"></a>

### `FUNC_INVERSE_SQRT`

Значение `19` · Перечисление `Function`

Возвращает обратный квадратный корень из аргумента.

<a id="entry-40c3d68e5c968e"></a>

### `FUNC_LOG`

Значение `20` · Перечисление `Function`

Натуральный логарифм.

<a id="entry-7647cd41e2ee2a"></a>

### `FUNC_LOG2`

Значение `21` · Перечисление `Function`

Логарифм по основанию 2.

<a id="entry-a35d07be649426"></a>

### `FUNC_RADIANS`

Значение `22` · Перечисление `Function`

Переводит значение из градусов в радианы.

<a id="entry-850e0927abec0f"></a>

### `FUNC_ROUND`

Значение `23` · Перечисление `Function`

Находит ближайшее к параметру целое число.

<a id="entry-ccb3be551e541d"></a>

### `FUNC_ROUNDEVEN`

Значение `24` · Перечисление `Function`

Находит ближайшее чётное число к параметру.

<a id="entry-35afc33cecb55a"></a>

### `FUNC_SIGN`

Значение `25` · Перечисление `Function`

Извлекает знак параметра, т.е. возвращает `-1`, если параметр отрицательный, `1`, если он положительный, и `0` в противном случае.

<a id="entry-1f53ecebb9b579"></a>

### `FUNC_SIN`

Значение `26` · Перечисление `Function`

Возвращает синус параметра.

<a id="entry-2dad5559bf2258"></a>

### `FUNC_SINH`

Значение `27` · Перечисление `Function`

Возвращает гиперболический синус параметра.

<a id="entry-f3ce3f2c620c8b"></a>

### `FUNC_SQRT`

Значение `28` · Перечисление `Function`

Возвращает квадратный корень из параметра.

<a id="entry-47425f1e1b9180"></a>

### `FUNC_TAN`

Значение `29` · Перечисление `Function`

Возвращает тангенс параметра.

<a id="entry-b2953332a8cd29"></a>

### `FUNC_TANH`

Значение `30` · Перечисление `Function`

Возвращает гиперболический тангенс параметра.

<a id="entry-45775e3d6c4a5c"></a>

### `FUNC_TRUNC`

Значение `31` · Перечисление `Function`

Возвращает значение, равное ближайшему целому числу к параметру, абсолютное значение которого не больше абсолютного значения параметра.

<a id="entry-3067825bb0e438"></a>

### `FUNC_ONEMINUS`

Значение `32` · Перечисление `Function`

Возвращает `1.0 - vector`.

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `33` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-398a8e0d4efd08"></a>

### `set_function(func: enum::VisualShaderNodeVectorFunc.Function) → void`

[visual_shader_nodes.cpp, строка 3114](../source/modules/da1c5bf4357422.html#f404)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9023e99915d229"></a>

### `get_function() → enum::VisualShaderNodeVectorFunc.Function`

[visual_shader_nodes.cpp, строка 3123](../source/modules/da1c5bf4357422.html#f405)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
