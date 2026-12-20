# Asset Management / Rooms

[Алфавитный указатель](../Функции.md)

## fx_create

`fx_create(filter_or_effect_name)` → `Struct.Fx`

**Статус** — Pure=`false`.

Эта функция используется для создания нового FX Структа для данного типа эффекта, который содержит информацию о воздействии и значениях для его параметров.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect_name` | `String` | Обязательный | Название фильтра/эффекта для создания (как строки). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a new FX Struct for a given effect type, which contains information on the effect and the values for its parameters.

`filter_or_effect_name` — The name of the filter/effect to create (as a string).

</details>

**Особенности применения**

- На этой странице перечислены имена фильтров/эффектов, которые вы можете использовать для выполнения этой функции: все типы фильтров/эффективных.
- Вы можете прочитать параметры созданного эффекта, позвонив fx_get_parameter/s на возвращенный struct и присвоив им новые значения, позвонив fx_set_parameter/s.
- Следует иметь в виду, что struct, возвращенный этой функцией, не будет содержать видимых элементов и может быть изменен только с помощью одной из функций фильтра/эффекта.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8709821cadb6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_create.htm)

## fx_get_name

`fx_get_name(filter_or_effect)` → `String`

**Статус** — Pure=`true`.

Эта функция используется для извлечения названия фильтра/эффекта из его struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct, чтобы получить название |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve the name of a filter/effect from its struct.

`filter_or_effect` — The FX struct to get the name of

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8a96751cb241) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_name.htm)

## fx_get_parameter

`fx_get_parameter(filter_or_effect, parameter_name)` → `Any`

**Статус** — Pure=`true`.

Эта функция используется для извлечения значения параметра из FX Struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct для получения параметра от |
| `parameter_name` | `String` | Обязательный | FX struct для получения параметра от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve the value of a parameter from an FX Struct.

`filter_or_effect` — The FX struct to get the parameter from

`parameter_name` — The FX struct to get the parameter from

</details>

**Особенности применения**

- Найти имена параметров для фильтра/эффекта на этой странице: FX Типы и параметры.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-f0041e889178) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter.htm)

## fx_get_parameter_names

`fx_get_parameter_names(filter_or_effect)` → `Array[String]`

**Статус** — Pure=`true`.

Эта функция используется для извлечения названия фильтра/эффекта из его struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct, чтобы получить имена параметров |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve the name of a filter/effect from its struct.

`filter_or_effect` — The FX struct to get the parameter names of

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-4fdab9f3283d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter_names.htm)

## fx_get_parameters

`fx_get_parameters(filter_or_effect)` → `Struct`

**Статус** — Pure=`true`.

Эта функция используется для извлечения struct, содержащего все параметры данного FX struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct для получения параметра от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve a struct containing all the parameters for the given FX struct.

`filter_or_effect` — The FX struct to get the parameter from

</details>

**Особенности применения**

- Вы можете получить имена всех параметров в отдельном массиве, позвонив fx_get_parameter_names(), или найти их на этой странице: FX Типы и параметры.
- Изменение значений в этом struct не будет применять эти изменения к фильтру/эффекту; вам нужно позвонить fx_set_parameters(), чтобы применить модифицированный struct обратно к фильтру/эффекту для любых изменений.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d21caf51f3a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameters.htm)

## fx_get_single_layer

`fx_get_single_layer(filter_or_effect)` → `Bool`

**Статус** — Pure=`true`.

Возвращается, если фильтр или эффект нажимают на один слой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct для получения параметра от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns if the filter or effect is forced on a single layer.

`filter_or_effect` — The FX struct to get the parameter from

</details>

**Особенности применения**

- Вы указываете FX struct (как возвращено из fx_create() или layer_get_fx()), и функция возвращает булеан, который показывает, включен ли режим одного слоя для FX.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6b8ce0a8b533) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_single_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_single_layer.htm)

## fx_set_parameter

`fx_set_parameter(filter_or_effect, parameter_name, val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для изменения значения параметра в данном FX struct. Вы указываете FX struct (как возвращено из fx_create() или layer_get_fx()), имя параметра как строку и его новое значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct - модификация |
| `parameter_name` | `String` | Обязательный | Название параметра для изменения значения (как строки) |
| `val` | `Real,Array` | Обязательный | Новое значение (новые значения) для данного параметра как реальное или массивное |

Подсказка имён компилятора — `fx_set_parameter(filter_or_effect,parameter_name,val,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to change the value of a parameter in the given FX struct. You specify an FX struct (as returned from fx_create() or layer_get_fx()), a parameter name as a string, and its new value.

`filter_or_effect` — The FX struct to modify

`parameter_name` — The name of the parameter to change the value of (as a string)

`val` — The new value(s) for that parameter as a real or array

</details>

**Особенности применения**

- Вы можете передавать несколько аргументов для параметра в случае, если это вектор, однако вы можете просто указать массив как единственный аргумент, который содержит ваше множество значений.
- Найти имена параметров для фильтра/эффекта на этой странице: FX Типы и параметры.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ae5d4607555d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameter.htm)

## fx_set_parameters

`fx_set_parameters(filter_or_effect, parameter_struct)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция используется для изменения параметров фильтра/эффекта. Вы указываете FX struct (при возврате с fx_create() или layer_get_fx()) и struct, содержащий его параметры (при возвращении с fx_get_parameters()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct - модификация |
| `parameter_struct` | `Struct` | Обязательный | A struct, содержащий параметры для фильтра/эффекта |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to change the parameters of a filter/effect. You specify an FX struct (as returned from fx_create() or layer_get_fx()) and a struct containing its parameters (as returned from fx_get_parameters()).

`filter_or_effect` — The FX struct to modify

`parameter_struct` — A struct containing the parameters for the filter/effect

</details>

**Особенности применения**

- Ваш параметр struct не обязан содержать каждый параметр, применимый к фильтру/эффекту, и только переменные, присутствующие в данном struct, будут обновляться для фильтра/эффекта.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-626409236dce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameters.htm)

## fx_set_single_layer

`fx_set_single_layer(filter_or_effect, enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для приведения фильтра или воздействия на один слой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct - модификация |
| `enable` | `Bool` | Обязательный | Флаг для того, чтобы фильтр или эффект были приложены к одному слою. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to force a filter or effect onto a single layer.

`filter_or_effect` — The FX struct to modify

`enable` — Flag for if the filter or effect should be forced on a single layer.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, когда вы позволяете режим единого слоя для FX, убедитесь, что вы применяете его к слою, который не является слоем FX, потому что слой FX сам по себе не содержит ничего и поэтому фильтр/эффект не будет виден.
- Вы указываете FX struct (как возвращено из fx_create() или layer_get_fx()) и булевое значение для запуска (true) или отключения (false) режима одного слоя.
- Ниже приводится визуальное описание фильтра, используемого в режиме одного слоя, отключенном (который является по умолчанию для всех слоев FX) и в режиме с одним слоями, который включен:

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a44219c512a0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_single_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_single_layer.htm)

## layer_add_instance

`layer_add_instance(layer_id, instance_id)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для перевода данного объекта из слоя, на котором он находится в настоящее время, в другой слой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение уровня объекта для цели (или название слоя как струна) |
| `instance_id` | `Id.Instance` | Обязательный | Идентификационное значение отдельного объекта для перехода к целевому слою |

Подсказка имён компилятора — `layer_add_instance(layer_id,instance)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to move a given instance from the layer it is currently on to another layer.

`layer_id` — The unique ID value of the instance layer to target (or the layer name as a string)

`instance_id` — The unique instance ID value of the instance to move over to the target layer

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не может быть использована для добавления нового примера объекта в слое. Вы должны были создать экземпляр объекта ранее и сохранить его ссылку в переменной.
- ПРИМЕЧАНИЕ Эта функция является действительной только в пределах нынешнего зала и не может использоваться, когда область применения изменена с использованием функции layer_set_target_room.
- Вы подаете идентификатор слоя (который вы получаете, когда создаёте слой с использованием layer_create) или название слоя (как строки - это будет иметь эффект эффективности) и идентификатор объекта для перемещения между слоями.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3af14aa0b26c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_add_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_add_instance.htm)

## layer_background_alpha

`layer_background_alpha(background_element_id, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует альфа (прозрачность) фонового изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `alpha` | `Real` | Обязательный | Alpha для фонового изображения, от 0 до 1 (по умолчанию является 1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the alpha (transparency) of the background sprite.

`background_element_id` — The unique ID value of the background element to change

`alpha` — The alpha for background sprite, from 0 to 1 (default is 1)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-15102612d449) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_alpha.htm)

## layer_background_blend

`layer_background_blend(background_element_id, blend)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует смешивание (или "обманку") фонового изображения, и значение по умолчанию составляет -1 (которое представляет собой константу c_white, которая также может использоваться). Любое другое значение (включая константы внутреннего цвета, такие как c_red или c_aqua) смешивает указанный цвет с оригинальным спринтным изображением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `blend` | `Constant.Color` | Обязательный | Цвет для смешивания с фоновым изображением (по умолчанию c_white) |

Подсказка имён компилятора — `layer_background_blend(background_element_id,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the blending (or "tinting") of the background sprite and the default value is -1 (which represents the constant c_white, which can also be used). Any other value (including internal colour constants like c_red, or c_aqua) will blend the specified colour with the original sprite.

`background_element_id` — The unique ID value of the background element to change

`blend` — The colour to blend with the background sprite (default is c_white)

</details>

**Особенности применения**

- Просьба обратить внимание на то, что вам следует попытаться ограничить смешивание на платформе HTML5 (если только не использовать веб-GL), поскольку каждый смешанный спрайт должен быть склеен отдельно, и поэтому многие смешанные спрайтные изображения могут отрицательно сказаться на эффективности (вы также можете установить размер кэша с помощью функции sprite_set_cache_size()).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5612fd68ff0f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_blend.htm)

## layer_background_create

`layer_background_create(layer_id, sprite)` → `Id.BackgroundElement`

**Статус** — Pure=`false`.

С помощью функции можно присвоить sprite снимок к слою, который будет использоваться в качестве фона в вашем проекте.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `sprite` | `Asset.GMSprite` | Обязательный | Используемый индекс изображения спрайта |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a sprite asset to a layer to be used as a background in your project.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`sprite` — The sprite index to be used

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получите, когда создаёте слой с использованием layer_create()) или название слоя (как струна - это будет иметь эффект функционирования) и индекс спрайта изображения (который будет называться sprite изображения, как показано в Asset Browser), и он будет добавлен к слою.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e1ef01f636ef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_create.htm)

## layer_background_destroy

`layer_background_destroy(background_element_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожит данный фоновый элемент.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Уникальное идентификационное значение фона, подлежащего уничтожению |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will destroy the given background element.

`background_element_id` — The unique ID value of the background to be destroyed

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-55460756efbb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_destroy.htm)

## layer_background_exists

`layer_background_exists(layer_id, background_element_id)` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для проверки и проверки наличия фонового элемента на каком-либо данном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check and see if a background element exists on any given layer.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`background_element_id` — The unique ID value of the background element to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Данная функция работает в пределах текущей целевой комнаты - по умолчанию комната, в которой она называется, - которая может быть установлена с помощью функции layer_set_target_room().

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7a1b672d2ecb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_exists.htm)

## layer_background_get_alpha

`layer_background_get_alpha(background_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения альфа-значения фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the alpha value of the background element.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ee53da3c14f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_alpha.htm)

## layer_background_get_blend

`layer_background_get_blend(background_element_id)` → `Constant.Color`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения смешанного цвета фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the blend colour of the background element.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9df9d544efaa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_blend.htm)

## layer_background_get_htiled

`layer_background_get_htiled(background_element_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения того, наносится ли фоновый элемент на горизонтальный уровень.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find out if the background element is tiled horizontally or not.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b2d5c38d93a2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_htiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_htiled.htm)

## layer_background_get_id

`layer_background_get_id(layer_id)` → `Id.BackgroundElement`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения уникального идентификационного значения фонового элемента на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID value of the background element on a layer.

`layer_id` — The unique ID value of the layer to target

</details>

**Особенности применения**

- Для слоев, созданных в режиме работы, это возвращает первый фоновый элемент, отнесенный к этому слою.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-969c366333ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_id.htm)

## layer_background_get_index

`layer_background_get_index(background_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущего значения индекса изображения фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current image index value of the background element.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7178a16defb0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_index.htm)

## layer_background_get_speed

`layer_background_get_speed(background_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущего значения мультипликатора скорости фонового элемента. По умолчанию значение равно 1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current speed multiplier value of the background element. Default value is 1.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-de84679db531) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_speed.htm)

## layer_background_get_sprite

`layer_background_get_sprite(background_element_id)` → `Asset.GMSprite`

**Статус** — Pure=`true`.

Функция служит для получения текущего значения индекса спрайта фонового элемента. Если элемент не имеет спрайтного изображения, функция вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current sprite index value of the background element. If the element has no sprite assigned, the function will return -1.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

**Особенности применения**

- Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create или когда вы используете функцию layer_background_get_id), и функция возвращает идентификатор, который представляет отображаемое изображение.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-68075f9653ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_sprite.htm)

## layer_background_get_stretch

`layer_background_get_stretch(background_element_id)` → `Bool`

**Статус** — Pure=`true`.

Функция служит для получения растягивающего состояния изображения фонового элемента. Функция возвращает либо true, если элемент sprite в настоящее время растянут, чтобы поместиться в комнату, либо false, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the stretched state of the background element sprite. The function will return either true if the element sprite is currently stretched to fit the room, or false if it is not.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8137a273b50f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_stretch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_stretch.htm)

## layer_background_get_visible

`layer_background_get_visible(background_element_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения видимого состояния фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the visible state of the background element. Note that this return value is not affected by whether the layer the element is on is visible or not.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cec7689d6e8e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_visible.htm)

## layer_background_get_vtiled

`layer_background_get_vtiled(background_element_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения того, наносится ли фоновый элемент вертикально или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find out if the background element is tiled vertically or not.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-da11312fc272) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_vtiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_vtiled.htm)

## layer_background_get_xscale

`layer_background_get_xscale(background_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущей шкалы множителя фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current scale multiplier value of the background element. Default value is 1.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7ecee90a4114) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_xscale.htm)

## layer_background_get_yscale

`layer_background_get_yscale(background_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущей шкалы множителя фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current scale multiplier value of the background element. Default value is 1.

`background_element_id` — The unique ID value of the background element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c5095d841d5b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_yscale.htm)

## layer_background_htiled

`layer_background_htiled(background_element_id, htile)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, следует ли накладывать на слой фоновый элемент горизонтально или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `htile` | `Bool` | Обязательный | Горизонтальная плитка, которая может составлять true или false |

Подсказка имён компилятора — `layer_background_htiled(background_element_id,tiled)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether the given background element on a layer should be tiled horizontally or not.

`background_element_id` — The unique ID value of the background element to change

`htile` — The horizontal tiling toggle, which can be true or false

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b6476d2204e0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_htiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_htiled.htm)

## layer_background_index

`layer_background_index(background_element_id, index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления индекса изображения фонового спрайта, который имеет несколько анимационных систем. Если вы устанавливаете значение вне диапазона анимационных рамок, то индекс изображения будет вращаться вокруг.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `index` | `Real` | Обязательный | Индекс изображения, используемый для фона |

Подсказка имён компилятора — `layer_background_index(background_element_id,image_index)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the image index of the background sprite which has multiple sub-images. If you set a value outside of the range of sub-images, then the image index will loop around.

`background_element_id` — The unique ID value of the background element to change

`index` — The image index to use for the background

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9300768e3e74) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_index.htm)

## layer_background_speed

`layer_background_speed(background_element_id, speed)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения скорости анимирующего спрайта изображения, которое было присвоено фоновому элементу. Если фоновый элемент не имеет спрайтного изображения или использующийся спринтный образ не имеет анимационных рамок, эта функция не будет иметь никакого эффекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `speed` | `Real` | Обязательный | Множитель скорости/значение, используемое для данного элемента |

Подсказка имён компилятора — `layer_background_speed(background_element_id,image_speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the speed of an animating sprite that has been assigned to a background element. If the background element has no sprite attached or the sprite used has no sub-images, this function will have no effect.

`background_element_id` — The unique ID value of the background element to change

`speed` — The speed multiplier/value to use for the element

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c3a359d709a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_speed.htm)

## layer_background_sprite

`layer_background_sprite(background_element_id, sprite_index)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете установить индекс спрайта фонового элемента. Если вы даете значение -1, то элемент не будет присваиваться спрайтного изображения (но он все еще будет существовать и может получить спрайтное изображение позже).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `sprite_index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для фонового элемента |

Подсказка имён компилятора — `layer_background_sprite(background_element_id,sprite)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can set the sprite index of the background element. If you give a value of -1, the element will have no sprite assigned (but will still exist and can have a sprite assigned again later).

`background_element_id` — The unique ID value of the background element to change

`sprite_index` — The sprite index of the sprite to use for the background element

</details>

**Особенности применения**

- Эта функция также имеет псевдоним layer_background_change().

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9e68a45a4ff9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_sprite.htm)

## layer_background_stretch

`layer_background_stretch(background_element_id, stretch)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете перетащить фоновый элемент, чтобы растянуть изображение, чтобы установить комнату или остаться в 1:1 с разрешением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `stretch` | `Bool` | Обязательный | Растяжение, которое может составлять true или false |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can toggle a background element sprite to stretch to fit the room or remain at 1:1 with the resolution.

`background_element_id` — The unique ID value of the background element to change

`stretch` — The stretch toggle, which can be true or false

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-90dfadf1006b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_stretch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_stretch.htm)

## layer_background_visible

`layer_background_visible(background_element_id, visible)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете перевернуть видимость фонового элемента. Обратите внимание, что это зависит от видимости слоя, и даже если фоновый элемент обозначен как видимый, его не будет нарисовать, если слой на нём обозначен как невидимый.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `visible` | `Bool` | Обязательный | Видимость может составлять true или false |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can toggle a background element's visibility. Note that this is dependent on the layer visibility, and even if the background element is flagged as visible, it will not be drawn if the layer it is on is flagged as not visible.

`background_element_id` — The unique ID value of the background element to change

`visible` — The visibility toggle, which can be true or false

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1e9c82bce50c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_visible.htm)

## layer_background_vtiled

`layer_background_vtiled(background_element_id, vtile)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, следует ли по вертикали отклеивать фоновый элемент на слое. Эта функция предназначена только для 2D проектов и не будет работать правильно, когда используется 3D проекция камеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `vtile` | `Bool` | Обязательный | Вертикальный торг плитки, который может составлять true или false |

Подсказка имён компилятора — `layer_background_vtiled(background_element_id,tiled)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether the given background element on a layer should be tiled vertically or not. This function is for 2D projects only, and will not work correctly when a 3D camera projection is used.

`background_element_id` — The unique ID value of the background element to change

`vtile` — The vertical tiling toggle, which can be true or false

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-fafe89176789) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_vtiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_vtiled.htm)

## layer_background_xscale

`layer_background_xscale(background_element_id, xscale)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления шкалы по оси x фонового элемента. Обратите внимание, что отрицательные значения действительны и будут "перевернуть" элемент вокруг положения (0, 0), так что шкала x -1 покажет изображение обратно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `xscale` | `Real` | Обязательный | Размеры взносов (1 не является масштабными) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the scale along the x-axis of a background element. Note that negative values are valid, and will "flip" the element around the (0, 0) position, so an x scale of -1 would show the image reversed.

`background_element_id` — The unique ID value of the background element to change

`xscale` — The scale value to use (1 is no scaling)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8692bb3acaa5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_xscale.htm)

## layer_background_yscale

`layer_background_yscale(background_element_id, speed)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления шкалы по оси y фонового элемента. Обратите внимание, что отрицательные значения действительны и будут "перевернуть" элемент вокруг положения (0, 0), так что х шкала -1 покажет изображение обратно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Единственное идентификационное значение фонового элемента для изменения |
| `speed` | `Real` | Обязательный | Множитель скорости/значение, используемое для данного элемента |

Подсказка имён компилятора — `layer_background_yscale(background_element_id,yscale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the scale along the y-axis of a background element. Note that negative values are valid, and will "flip" the element around the (0, 0) position, so an x scale of -1 would show the image reversed.

`background_element_id` — The unique ID value of the background element to change

`speed` — The speed multiplier/value to use for the element

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5545a2f98966) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_yscale.htm)

## layer_clear_fx

`layer_clear_fx(layer_name_or_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для очистки FX struct, которая применяется к указанному слою.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name_or_id` | `String,Id.Layer` | Обязательный | Название или идентификатор слоя для модификации |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to clear the FX struct that is applied to the specified layer.

`layer_name_or_id` — The name or ID of the layer to modify

</details>

**Особенности применения**

- Если вы используете эту функцию, чтобы временно отключить эффект и восстановить его слой, вы должны сначала сохранить FX struct для слоя, позвонив layer_get_fx(), а затем назовите эту функцию, чтобы очистить его на слое.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-fcdf3ef74fb8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_clear_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_clear_fx.htm)

## layer_create

`layer_create(depth, [name])` → `Id.Layer`

**Статус** — Pure=`false`.

Эта функция используется для создания нового слоя в пределах текущей комнаты. Если вы не указываете название слоя, то созданному слою будет присвоено имя с форматом "_layer_XXX", где "XXX" является значением гекса, используемым для придания слою уникального имени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `depth` | `Real` | Обязательный | Глубина, на которой должен быть создан слой. |
| `name` | `String` | Необязательный | Название для указания слоя (строка - факультативная) |

Подсказка имён компилятора — `layer_create(depth,name*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a new layer within the current room. If you do not specify the name of the layer, then the created layer will be assigned a name with the format "_layer_XXX", where "XXX" is a hex value used to give the layer a unique name.

`depth` — The depth that the layer has to be created at.

`name` — The name to give the layer (a string - optional)

</details>

**Особенности применения**

- Вы подаете глубину, которую должен занимать новый слой, и функция возвращает идентификатор слоя, который затем может быть использован для доступа к слою в дальнейших функциях.
- Вы также можете предоставить факультативное "имя" аргумент, который позволит вам дать слою конкретное имя (в качестве строки), и вместо использования идентификатора для доступа к слою вы можете использовать эту строки имени вместо этого, хотя следует отметить, что использование строк имени окажет большее влияние на результативность, чем просто идентификатор.
- При определении глубинного значения это будет выше "дальней" от камеры, слой будет ближе к камере, и если у вас есть три слоя с глубинами -100, 0, 100, то слои будут рисовать в порядке 100, 0, -100, так что "верхний" слой (то есть, ближайший к виде камеры и так притягиваемый ко всему остальному) будет слоем с глубиной -100.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-89cceee42e8e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_create.htm)

## layer_depth

`layer_depth(layer_id, depth)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения глубины данного слоя, изменяя порядок передачи его содержимого на экран.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для определения глубины (или названия слоя как струна) |
| `depth` | `Real` | Обязательный | Новая глубина слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change the depth of the given layer, changing the order in which its contents will be rendered to the screen.

`layer_id` — The unique ID value of the layer to set the depth of (or the layer name as a string)

`depth` — The new depth for the layer

</details>

**Особенности применения**

- Если вы попытаетесь нарисовать что-то на глубине, близкой к максимальной глубине и минимальной глубине, то их не следует набирать из-за неточностей, внесенных в расчеты.
- Вы подаете идентификатор слоя (который вы получаете, когда создаёте слой с использованием layer_create) или название слоя (как струна - это будет иметь эффект эффективности), и затем предоставляете новую глубину для его установки (общее значение от -16000 до 160000).
- Ниже приводится схема глубины слоев:
- Пример глубины слоя Заметьте, что вы можете проверить глубину слоя в любое время с использованием функции layer_get_depth.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-aa8580aa40aa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_depth.htm)

## layer_destroy

`layer_destroy(layer_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожит данный слой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для уничтожения (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will destroy the given layer.

`layer_id` — The unique ID value of the layer to destroy (or the layer name as a string)

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получите, когда создаёте слой с использованием layer_create()) или название слоя (как струна - это будет иметь эффект эффективности), и это удалит его из текущей комнаты.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b00ed2d3387b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy.htm)

## layer_destroy_instances

`layer_destroy_instances(layer_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для уничтожения всех образцов объекта, отнесенных к данному слою.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для определения глубины (или названия слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to destroy all the instances assigned to the given layer.

`layer_id` — The unique ID value of the layer to set the depth of (or the layer name as a string)

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как струна - это будет иметь эффект функционирования), и затем все примеры объекта, которые находятся на слое, будут удалены из игры, что приведет к их разрушению и Clean Up событиям.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5400b0511346) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy_instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy_instances.htm)

## layer_element_move

`layer_element_move(element_id, layer_id)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы переместить элемент из одного слоя в другой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `element_id` | `Any` | Обязательный | Уникальное идентификационное значение элемента, который должен быть перенесен |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для перемещения элемента в (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to move an element from one layer to another.

`element_id` — The unique ID value of the element to move

`layer_id` — The unique ID value of the layer to move the element to (or the layer name as a string)

</details>

**Особенности применения**

- Вы даете идентификатор элемента, возвращаемый функцией, используемой для создания элемента или редактора комнаты или функции layer_get_all_elements(), и затем вы даете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6e585b271983) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_element_move.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_element_move.htm)

## layer_enable_fx

`layer_enable_fx(layer_name_or_id, enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для обеспечения FX для указанного слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name_or_id` | `String,Id.Layer` | Обязательный | Название или идентификатор слоя для модификации |
| `enable` | `Bool` | Обязательный | Включено |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to enable FX for a specified layer.

`layer_name_or_id` — The name or ID of the layer to modify

`enable` — Enabled

</details>

**Особенности применения**

- Проход в false году не удалит FX из слоя, а сделает его невидимым.
- Аналогичным образом, проход в true году ничего не сделает, если к слою не будет применена FX.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0643a99f2420) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_enable_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_enable_fx.htm)

## layer_exists

`layer_exists(layer_name)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки наличия данного слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name` | `String,Id.Layer` | Обязательный | Название слоя (строка или идентификационное значение) |

Подсказка имён компилятора — `layer_exists(layer_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if the given layer exists.

`layer_name` — The name of the layer (a string or ID value)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Данная функция работает в пределах текущей целевой комнаты - по умолчанию комната, в которой она называется, - которая может быть установлена с помощью функции layer_set_target_room().
- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как струна - это будет иметь эффект эффективности), и функция возвращает булевое значение true, если оно существует, или false, если нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7d33716a3051) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_exists.htm)

## layer_force_draw_depth

`layer_force_draw_depth(force, depth)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция заставляет набирать все слои на заданной глубине z. Обратите внимание, что это, как правило, предназначено только для использования с наследными проектами из предыдущей версии GameMaker, где глубина может быть выше или ниже допустимого диапазона слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `force` | `Bool` | Обязательный | Включается ли установка (включается до true или отключается (включается до false) Z |
| `depth` | `Real` | Обязательный | Новая глубина Z |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function forces all layers to be drawn at the specified z depth. Note that this is generally only for use with legacy projects from previous version of GameMaker where you could have draw depths higher or lower than the permitted layer range.

`force` — Whether to enable (set to true or disable (set to false) Z depth forcing

`depth` — The new Z depth

</details>

**Особенности применения**

- Это не меняет порядка, в который вносятся слои, и они будут все еще вестись в глубоком порядке, это просто меняет значение z.
- Следует отметить, что это, как правило, предназначено только для использования с унаследованными проектами предыдущих версий GameMaker, где глубина может быть выше или ниже допустимого диапазона слоя.
- Эта функция будет преобладать над глубиной, установленной на gpu_set_depth в любом объекте, функционирующем в пределах указанного слоя.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-43183834fdd0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_force_draw_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_force_draw_depth.htm)

## layer_fx_is_enabled

`layer_fx_is_enabled(layer_name_or_id)` → `Bool`

**Статус** — Pure=`false`.

Эта функция используется для проверки того, установлен ли FX для указанного слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name_or_id` | `String,Id.Layer` | Обязательный | Название или идентификатор слоя для модификации |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to check if FX is enabled for a specified layer.

`layer_name_or_id` — The name or ID of the layer to modify

</details>

**Особенности применения**

- Вы указываете либо ID, либо название слоя, которое вы хотите нацелить, и функция возвращает булевое значение, указывающее, установлен ли FX слоя (true) или отключен (false).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1996c1b0d03a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_fx_is_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_fx_is_enabled.htm)

## layer_get_all

`layer_get_all()` → `Array[Id.Layer]`

**Статус** — Pure=`true`.

Эта функция возвращает массив, населённый уникальными идентификационными значениями каждого слоя в комнате.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return an array populated with the unique ID values of each layer in the room.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3e3149413293) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all.htm)

## layer_get_all_elements

`layer_get_all_elements(layer_id)` → `Array[Any]`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для получения идентификаторов элементов данного слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для получения элементов из (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the element IDs of the given layer.

`layer_id` — The unique ID value of the layer to get the elements from (or the layer name as a string)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ С использованием кода для работы со слоями означает, что вы можете присвоить различные типы элементов одному и тому же слою - так что у вас могут быть спрайтные активы изображения вместе с предметными примерами, например, - в этом случае вы можете использовать функцию layer_get_element_type для получения типа элемента, к которому относится идентификатор.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2d533778503b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all_elements.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all_elements.htm)

## layer_get_depth

`layer_get_depth(layer_id)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить значение глубины, связанное с данным слоем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для глубины (или названия слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the depth value associated with a given layer.

`layer_id` — The unique ID value of the layer to get the depth of (or the layer name as a string)

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create) или название слоя (как струна - это будет иметь эффект эффективности), и функция возвращает глубину слоя как число плавающей точки.
- Обратите внимание, что глубина определяется как более высокая от "дальней" от камеры и опускать "ближе" к камере, так что если у вас есть три слоя с глубинами -100, 0, 100, то слои будут нарисованы в порядке 100, 0, -100, так что "верхний" слой (т.е. ближайший к виде камеры и таким образом нарисованный над всем остальным) будет слоем с глубиной -100.
- Ниже приводится схема глубины слоев:

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d6cf6702d692) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_depth.htm)

## layer_get_element_layer

`layer_get_element_layer(element_id)` → `Id.Layer`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для получения идентификатора слоя, который включен. Если идентификатор элемента не является действительным, функция вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `element_id` | `Any` | Обязательный | Единственное идентификационное значение элемента для получения слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the Layer ID that the given element is on. If the element ID given is not a valid one, then the function will return -1.

`element_id` — The unique ID value of the element to get the layer of

</details>

**Особенности применения**

- Вы подаете уникальное идентификационное значение элемента (например, в соответствии с функцией, создавшей элемент, или с функции Room Editor), и функция возвращает уникальный идентификатор слоя, на котором находится элемент.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-380d96c3cacf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_layer.htm)

## layer_get_element_type

`layer_get_element_type(element_id)` → `Constant.LayerElementType`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить тип элемента данного элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `element_id` | `Any` | Обязательный | Единственное идентификационное значение элемента для получения типа |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the element type for the given element.

`element_id` — The unique ID value of the element to get the type of

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция является наиболее полезной, если у вас есть несколько различных типов элементов, отнесенных к одному слою, и вы можете получить список всех элементов на любом данном слое, используя функцию layer_get_all_elements.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0e58861a3b9f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_type.htm)

## layer_get_flexpanel_node

`layer_get_flexpanel_node(layer_name)` → `Pointer.FlexpanelNode`

**Статус** — Pure=`true`.

Эта функция позволяет получить узел Flex Glown (Flex) на уровне UI.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name` | `String` | Обязательный | Уникальное название слоя UI. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function retrieves the root-level flexpanel node on a UI layer.

`layer_name` — The unique name of the UI layer.

</details>

**Особенности применения**

- TIP Для возвращения узла struct используется flexpanel_node_get_struct. Содержимое возвращенного узла struct определяется здесь: Flex struct
- Вы можете использовать Flex Group функции с возвращаемым узлом.
- Это получает Flex Goard узел слоя UI и извлекает детскую панель под названием "Herarts".

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0abffc1ba426) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/UI_Layers/layer_get_flexpanel_node.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/UI_Layers/layer_get_flexpanel_node.htm)

## layer_get_forced_depth

`layer_get_forced_depth()` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения Z глубины, установленной для создания слоев в комнате.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the Z depth set for rendering layers within the room.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-96caf27a65f4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_forced_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_forced_depth.htm)

## layer_get_fx

`layer_get_fx(layer_name_or_id)` → `Struct.Fx`

**Статус** — Pure=`true`.

Эта функция используется для извлечения FX struct для слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name_or_id` | `String,Id.Layer` | Обязательный | Название или идентификатор слоя для модификации |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve the FX struct for a layer.

`layer_name_or_id` — The name or ID of the layer to modify

</details>

**Особенности применения**

- Если указанный слой не имеет фильтров/эффектов, на него наносится функция возврата -1.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a4f4d39c51b9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_get_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_get_fx.htm)

## layer_get_hspeed

`layer_get_hspeed(layer_id)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для извлечения горизонтальной скорости (в пикселях на рамку игры) слоя в пределах текущей комнаты. По умолчанию 0 (если только не установлен в редакторе комнаты).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для получения горизонтальной скорости от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to retrieve the horizontal speed (in pixels per game frame) of the layer within the currently scoped room. Default is 0 (unless set in the room editor).

`layer_id` — The unique ID value of the layer to get the horizontal speed from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ff0c77af3093) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_hspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_hspeed.htm)

## layer_get_id

`layer_get_id(layer_name)` → `Id.Layer`

**Статус** — Pure=`true`.

Возвращает идентификатор слоя по имени. Имя должно соответствовать слою в целевой комнате. Спецификация предупреждает об ошибке при обращении к отсутствующему слою.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name` | `String` | Обязательный | Название слоя (струны) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the unique ID value for a given layer. Note that if you give the name of a layer that does not exist in the current room, then you will get an error and the project will crash.

`layer_name` — The name of the layer (a string)

</details>

**Особенности применения**

- В IDE все слои имеют имя и тип, и для того чтобы иметь возможность редактировать или изменять их с помощью кода, вы должны получить идентификатор слоя.
- Если вы создадите новый слой с помощью кода, используя функцию layer_create(), то эта функция вернет идентификатор вместо него (динамически созданные слои не получают имена, если они не указаны).
- Обратите внимание, что если вы назовете название слоя, который не существует в текущей комнате, функция вернется -1.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c90ffce3f297) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id.htm)

## layer_get_id_at_depth

`layer_get_id_at_depth(depth)` → `Array[Id.Layer]`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить идентификаторы всех слоев, отнесенных к конкретной глубине.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `depth` | `Real` | Обязательный | Глубина, чтобы проверить и получить документы слоя. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the IDs of all layers assigned a specific depth.

`depth` — The depth to check and retrieve the layer IDs from.

</details>

**Особенности применения**

- Вы даете глубину для проверки, и функция возвращает стрелку с 1 или более позициями в зависимости от того, есть ли какие-либо слои на данной глубине или нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-700309ced746) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id_at_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id_at_depth.htm)

## layer_get_name

`layer_get_name(layer_id)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить название данного слоя. Если слой не является одним из редакторов комнаты (т.е. он был создан с использованием layer_create()), то пустая строка будет возвращена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для получения названия |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the name of the given layer. If the layer is not one of the room editor ones (i.e.: it was created using layer_create()) then an empty string will be returned.

`layer_id` — The unique ID value of the layer to get the name of

</details>

**Особенности применения**

- Вы обеспечиваете уникальное идентификаторовое значение слоя, и если слой является одним из названных слоев, созданных в The Room Editor, то функция возвращает строки с названием слоя.
- Если неверный идентификатор слоя или его название или данный слой не найден, функция возвращается -1.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d13097a63688) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_name.htm)

## layer_get_script_begin

`layer_get_script_begin(layer_id)` → `Function`

**Статус** — Pure=`true`.

Эта функция возвращает функцию, выделенную для работы в начале ввода данного слоя, или она возвращает неверный идентификатор (-1), если функция не установлена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the function assigned to run at the start of rendering the given layer, or it will return an invalid handle (-1) if no function is assigned.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получаете, когда вы создаёте слой с использованием layer_create) или название слоя (как строки - это будет иметь эффект функционирования), и эта функция возвращает функцию, выделенную для запуска в начале отображения этого слоя, или возвращает неверный идентификатор (-1), если функция не установлена.
- Скриптовые функции можно написать на уровне layer_script_begin и layer_script_end.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-343c2cfaca4f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_begin.htm)

## layer_get_script_end

`layer_get_script_end(layer_id)` → `Function`

**Статус** — Pure=`true`.

Эта функция возвращает индекс скриптовой функции функции, выделенной для выполнения в конце ввода данного слоя, или она вернется -1, если функция не установлена. Вы можете присвоить функции скрипта к слою с layer_script_begin() и layer_script_end().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the script function index of the function assigned to run at the end of rendering the given layer, or it will return -1 if no function is assigned. You can assign script functions to a layer with layer_script_begin() and layer_script_end().

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получаете, когда вы создаёте слой с использованием layer_create) или название слоя (как строки - это будет иметь эффект эффективности), и эта функция возвращает функцию, выделенную для работы в конце описания этого слоя, или возвращает неверный идентификатор (-1), если функция не установлена.
- Скриптовые функции можно написать на уровне layer_script_begin и layer_script_end.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c62c7113a3e7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_end.htm)

## layer_get_shader

`layer_get_shader(layer_id)` → `Asset.GMShader`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, имеет ли данный слой программу GPU. Функция возвращает либо индекс программы GPU программы GPU, либо -1, если программа GPU не установлена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if the given layer has a shader assigned to it. The function will return either the shader index of the shader assigned, or -1 if no shader is assigned.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-bc24da2e9d3e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_shader.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_shader.htm)

## layer_get_target_room

`layer_get_target_room()` → `Asset.GMRoom`

**Статус** — Pure=`true`.

Эта функция вернул бы текущую комнату, которая была бы нацелена на функции слоя.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current room being targeted by the layer functions.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a731cb98becd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_target_room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_target_room.htm)

## layer_get_type

`layer_get_type(layer_id)` → `Constant.LayerType`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить тип данного слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для получения типа (или названия слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the type of a given layer.

`layer_id` — The unique ID value of the layer to get the type of (or the layer name as a string)

</details>

**Особенности применения**

- Это проверяет, является ли слой, на котором находится объект, слоем UI.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-51dc59d1f0d3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_type.htm)

## layer_get_visible

`layer_get_visible(layer_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, виден ли слой или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check whether a layer is visible or not.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-60bcbe2e3cb9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_visible.htm)

## layer_get_vspeed

`layer_get_vspeed(layer_id)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для получения вертикальной скорости (в пикселях на рамку игры) слоя в пределах текущей комнаты. По умолчанию 0 (если только не установлен в редакторе комнаты).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для получения вертикальной скорости от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to retrieve the vertical speed (in pixels per game frame) of the layer within the currently scoped room. Default is 0 (unless set in the room editor).

`layer_id` — The unique ID value of the layer to get the vertical speed from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-93cdfe508edf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_vspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_vspeed.htm)

## layer_get_x

`layer_get_x(layer_id)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для извлечения x положения слоя в пределах текущей комнаты. По умолчанию 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для определения положения x |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to retrieve the x position of the layer within the currently scoped room. Default is 0.

`layer_id` — The unique ID value of the layer to get the x position of

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-4d78852f214a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_x.htm)

## layer_get_y

`layer_get_y(layer_id)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для извлечения положения y слоя в пределах текущей комнаты. По умолчанию 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для определения положения y |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to retrieve the y position of the layer within the currently scoped room. Default is 0.

`layer_id` — The unique ID value of the layer to get the y position of

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cde8993db7ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_y.htm)

## layer_has_instance

`layer_has_instance(layer_id, instance_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, присвоен ли данный объект в настоящее время данному слою.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `instance_id` | `Id.Instance` | Обязательный | Идентификатор уникального объекта или указатель объекта в примере объекта для проверки |

Подсказка имён компилятора — `layer_has_instance(layer_id,instance)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if a given instance is currently assigned to the given layer.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`instance_id` — The unique instance ID or the object index of the instance to check for

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-91efcb1c7fcd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_has_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_has_instance.htm)

## layer_hspeed

`layer_hspeed(layer_id, hspd)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для установления горизонтальной скорости (в пикселях на рамку игры) слоя в пределах текущей комнаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для определения горизонтальной скорости |
| `hspd` | `Real` | Обязательный | Горизонтальная скорость (в пикселях на рамку игры) для установки |

Подсказка имён компилятора — `layer_hspeed(layer_id,speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to set the horizontal speed (in pixels per game frame) of the layer within the currently scoped room.

`layer_id` — The unique ID value of the layer to set the horizontal speed of

`hspd` — The horizontal speed (in pixels per game frame) to set

</details>

**Особенности применения**

- Эта функция не влияет на какие-либо примеры объекта, уже содержащиеся или позднее добавленные в слое - они остаются в их положении (x, y), если только эти снимки объекта не контролируются последовательностью (т.е. когда in_sequence равен true).
- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create) или название слоя (как струна - это будет иметь эффект эффективности) и значение скорости для установки, где положительное значение вправо и отрицательное значение влево.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1570aad29d6a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_hspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_hspeed.htm)

## layer_instance_get_instance

`layer_instance_get_instance(element_id)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения уникального идентификатора объекта данного элемента объекта. Если элемент не является объектом, функция возвращается -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `element_id` | `Any` | Обязательный | Уникальное идентификационное значение элемента объекта |

Подсказка имён компилятора — `layer_instance_get_instance(instance_element_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the unique instance ID of the given instance element. If the element is not an instance, the function will return -1.

`element_id` — The unique ID value of the instance element to get the ID of

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-10c46ceeedc2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_instance_get_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_instance_get_instance.htm)

## layer_is_draw_depth_forced

`layer_is_draw_depth_forced()` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения Z глубины, установленной для создания слоев в комнате.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the Z depth set for rendering layers within the room.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-abcf414de27e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_is_draw_depth_forced.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_is_draw_depth_forced.htm)

## layer_particle_alpha

`layer_particle_alpha(particle_element_id, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения альфа-значения элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), а затем устанавливает новое альфа-значение в диапазоне от 0 (прозрачное) до 1 (ораке).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `alpha` | `Real` | Обязательный | Новое альфа-значение в диапазоне от 0 (прозрачное) до 1 (ораковое) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change alpha value of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the new alpha value in range from 0 (transparent) to 1 (opaque).

`particle_element_id` — The unique ID of the particle system element

`alpha` — The new alpha value in range from 0 (transparent) to 1 (opaque)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ad0d9fa079c9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_alpha.htm)

## layer_particle_angle

`layer_particle_angle(particle_element_id, angle)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для изменения угла вращения элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете использовать layer_particle_get_id()), а затем устанавливает новый угол для использования (в градусах).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `angle` | `Real` | Обязательный | Новый угол вращения в градусах |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change angle of rotation of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the new angle to use (in degrees).

`particle_element_id` — The unique ID of the particle system element

`angle` — The new angle of rotation in degrees

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это значение представляет собой угол элемента, который отличается от угла, который вы установили с использованием part_system_angle.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-64d4fe2e3341) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_angle.htm)

## layer_particle_blend

`layer_particle_blend(particle_element_id, color)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения цвета смеси элемента системы частиц. Вы обеспечиваете идентификатор элемента системы частиц (который вы можете использовать layer_particle_get_id()) и затем устанавливает новый цвет смеси для использования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `color` | `Constant.Color` | Обязательный | Новый цвет смеси |

Подсказка имён компилятора — `layer_particle_blend(particle_element_id,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change blend colour of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the new blend colour to use.

`particle_element_id` — The unique ID of the particle system element

`color` — The new blend colour

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7f9523a75443) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_blend.htm)

## layer_particle_get_alpha

`layer_particle_get_alpha(particle_element_id)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для извлечения альфа-значения элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает значение в диапазоне от 0 (прозрачное) до 1 (ораковое).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve alpha value of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns a value in range from 0 (transparent) to 1 (opaque).

`particle_element_id` — The unique ID of the particle system element

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1df5dc6f5597) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_alpha.htm)

## layer_particle_get_angle

`layer_particle_get_angle(particle_element_id)` → `Real`

**Статус** — Pure=`false`.

Функция служит для восстановления вращения элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает вращение элемента слоя в градусах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve rotation of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the layer element's rotation in degrees.

`particle_element_id` — The unique ID of the particle system element

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция получает угол элемента, который отличается от значения, установленного с использованием part_system_angle.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6f037819fcc6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_angle.htm)

## layer_particle_get_blend

`layer_particle_get_blend(particle_element_id)` → `Constant.Color`

**Статус** — Pure=`false`.

Функция служит для извлечения смешанного цвета элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает цвет смеси элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve blend colour of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the layer element's blend colour.

`particle_element_id` — The unique ID of the particle system element

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-50a964f12f12) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_blend.htm)

## layer_particle_get_id

`layer_particle_get_id(layer_id, particle_element_name)` → `Id.ParticleElement`

**Статус** — Pure=`true`.

Функция служит для извлечения уникального идентификационного значения элемента системы частиц на слое. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create() или когда вы используете название слоя вместе с layer_get_id()) и наименование элемента системы частиц, как определено в Room Editor. Функция возвращает идентификационное значение, связанное с этим элементом системы частиц на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели |
| `particle_element_name` | `String` | Обязательный | Единственное название элемента системы частиц на слое, определенное в Room Editor |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID value of a particle system element on a layer. You supply the layer ID (which you get when you create the layer using layer_create() or when you use the layer name along with layer_get_id()) and the name of the particle system element as defined in the Room Editor. The function will return the ID value associated with that particle system element on the layer.

`layer_id` — The unique ID value of the layer to target

`particle_element_name` — The unique name of the particle system element on the layer as defined in the Room Editor

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a68f857bddb4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_id.htm)

## layer_particle_get_instance

`layer_particle_get_instance(particle_element_id)` → `Id.ParticleSystem`

**Статус** — Pure=`true`.

Функция служит для извлечения уникального идентификатора объекта системы частиц, связанного с элементом системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает идентификатор объекта системы частиц, связанный с элементом слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID of a particle system instance associated with a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the particle system instance ID associated with the layer element.

`particle_element_id` — The unique ID of the particle system element

</details>

**Особенности применения**

- Обратите внимание, что этот код изменяет положение и угол объекта системы частиц, а не положение и угол элемента системы частиц (который вы бы установили на layer_particle_x, layer_particle_y и layer_particle_angle вместо этого).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b7270b8e055f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_instance.htm)

## layer_particle_get_system

`layer_particle_get_system(particle_element_id)` → `Asset.GMParticleSystem`

**Статус** — Pure=`true`.

Функция служит для извлечения актива системы частиц, связанного с элементом системы частиц. Вы поставляете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает актив системы частиц, связанный с элементом слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the particle system asset associated with a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the particle system asset associated with the layer element.

`particle_element_id` — The unique ID of the particle system element

</details>

**Особенности применения**

- Обратите внимание, что на слое могут быть только элементы системы частиц, поскольку layer_particle_get_system берет элемент типа layerelementtype_particlesystem.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6cd03bdab23a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_system.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_system.htm)

## layer_particle_get_x

`layer_particle_get_x(particle_element_id)` → `Real`

**Статус** — Pure=`false`.

Функция служит для восстановления положения на оси x элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает положение элемента слоя на оси x.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve position on the x axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the layer element's position on the x axis.

`particle_element_id` — The unique ID of the particle system element

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция получает x смещение элемента, которое отличается от значения, установленного с использованием part_system_position.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e3bc378a26af) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_x.htm)

## layer_particle_get_xscale

`layer_particle_get_xscale(particle_element_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для восстановления масштабирования по оси x элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает масштаб элемента слоя по оси x.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve scaling on the x axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the layer element's scale on the x axis.

`particle_element_id` — The unique ID of the particle system element

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9c3041c8fead) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_xscale.htm)

## layer_particle_get_y

`layer_particle_get_y(particle_element_id)` → `Real`

**Статус** — Pure=`false`.

Функция служит для восстановления положения на оси y элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает положение элемента слоя на оси y.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve position on the y axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the layer element's position on the y axis.

`particle_element_id` — The unique ID of the particle system element

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция получает y смещение элемента, которое отличается от значения, установленного с использованием part_system_position.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-30a42a3c5054) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_y.htm)

## layer_particle_get_yscale

`layer_particle_get_yscale(particle_element_id)` → `Rela`

**Статус** — Pure=`true`.

Функция служит для восстановления масштабирования по оси y элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), и функция возвращает шкалу элемента слоя по оси y.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve scaling on the y axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()) and the function returns the layer element's scale on the y axis.

`particle_element_id` — The unique ID of the particle system element

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5b30b45ef310) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_yscale.htm)

## layer_particle_x

`layer_particle_x(particle_element_id, x)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для изменения положения на оси x элемента системы частиц. Вы подаете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), а затем устанавливает значение x для использования (на основе координат комнаты).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `x` | `Real` | Обязательный | Новое положение по оси х |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change position on the x axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the x value to use (based on the room coordinates).

`particle_element_id` — The unique ID of the particle system element

`x` — The new position on the x axis

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это значение представляет собой x смещение элемента, которое отличается от значения, установленного вами с использованием part_system_position.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-32228b65c6b4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_x.htm)

## layer_particle_xscale

`layer_particle_xscale(particle_element_id, xscale)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для изменения масштабирования по оси x элемента системы частиц. Вы обеспечиваете идентификацию элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), а затем устанавливает значение новой шкалы для использования (на основе координат комнаты).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `xscale` | `Real` | Обязательный | Новая шкала по оси х |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change scaling on the x axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the new scale value to use (based on the room coordinates).

`particle_element_id` — The unique ID of the particle system element

`xscale` — The new scale on the x axis

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a4665fb16436) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_xscale.htm)

## layer_particle_y

`layer_particle_y(particle_element_id, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения положения на оси y элемента системы частиц. Вы обеспечиваете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), а затем устанавливает значение y для использования (на основе координат комнаты).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `y` | `Real` | Обязательный | Новое положение по оси y |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change position on the y axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the y value to use (based on the room coordinates).

`particle_element_id` — The unique ID of the particle system element

`y` — The new position on the y axis

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это значение представляет собой y смещения элемента, которое отличается от значения, установленного вами с использованием part_system_position.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-14382e5d0618) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_y.htm)

## layer_particle_yscale

`layer_particle_yscale(particle_element_id, yscale)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения масштабирования по оси y элемента системы частиц. Вы обеспечиваете идентификатор элемента системы частиц (который вы можете получить с помощью layer_particle_get_id()), а затем устанавливаете значение новой шкалы для использования (на основе координат комнаты).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `particle_element_id` | `Id.ParticleElement` | Обязательный | Единственный идентификационный номер элемента системы частиц |
| `yscale` | `Real` | Обязательный | Новая шкала по оси y |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change scaling on the y axis of a particle system element. You supply the particle system element ID (which you can get using layer_particle_get_id()), and then set the new scale value to use (based on the room coordinates).

`particle_element_id` — The unique ID of the particle system element

`yscale` — The new scale on the y axis

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1abf1c2f3df4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_yscale.htm)

## layer_reset_target_room

`layer_reset_target_room()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для перенастраивания цели слоя в текущую комнату.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to reset the layer target to the current room.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-87315ebbca3b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_reset_target_room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_reset_target_room.htm)

## layer_script_begin

`layer_script_begin(layer_id, script)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно присвоить функцию сценария слою, и она будет названа до того, как слой будет передан.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `script` | `Asset.GMScript,Function,Real` | Обязательный | Индекс функции сценария, относящийся к слою (или -1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a script function to a layer and it will be called before the layer is rendered.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`script` — The script function index to assign to the layer (or -1)

</details>

**Особенности применения**

- Эта функция не предназначена для участия в Draw или Step мероприятиях, а скорее должна быть включена только в начале комнаты в Кодексе создания комнат или в Create события Room Start события объекта.
- При добавлении функции в слой, таким образом, она будет осуществляться в начале каждого из различных событий рисования, так что вы можете проверить в заданной функции, какое событие в настоящее время производит и адаптирует код к иску.
- Эта функция может быть любой функцией, которую можно призвать к исполнению (т.е. ко всему, за что is_callable возвращает true).
- В этом расширенном примере мы сначала покажем вам, как простая функция скрипта структурирована для настройки некоторых параметров программы GPU так, чтобы при нарисовании данного слоя эта функция будет запущена и программа GPU будет работать правильно.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8015d73a8546) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_begin.htm)

## layer_script_end

`layer_script_end(layer_id, script)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно назначить скриптовую функцию на слое, и она будет названа после передачи слоя. Обратите внимание, что эта функция не предназначена для вызова в каких-либо сценарных событиях или ступенях, а скорее должна вызываться только в начале комнаты в коде создания комнат или в Create событии / Room Start события объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `script` | `Asset.GMScript,Function,Real` | Обязательный | Индекс функции сценария, относящийся к слою (или -1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a script function to a layer and it will be called after the layer is rendered. Note that the function is not meant to be called in any draw events or step events, but rather only needs to be called at the start of the room in the Room Creation Code or in the Create Event / Room Start Event of an instance.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`script` — The script function index to assign to the layer (or -1)

</details>

**Особенности применения**

- Эта функция не предназначена для участия в Draw или Step мероприятиях, а скорее должна быть включена только в начале комнаты в Кодексе создания комнат или в Create события Room Start события объекта.
- При добавлении функции в слой таким образом она будет запущена в конце каждого из различных событий рисования, так что вы можете проверить в заданной функции, какое событие в настоящее время завершено, и адаптировать код к иску.
- В этом расширенном примере мы сначала покажем вам, как простая функция скрипта структурирована для настройки некоторых параметров программы GPU так, чтобы при нарисовании данного слоя эта функция будет запущена и программа GPU будет работать правильно.
- Затем у нас будет совпадающая функция для перезагрузки программы GPU после выполнения всего рисунка:

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-93720739cdf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_end.htm)

## layer_sequence_alpha

`layer_sequence_alpha(sequence_element_id, alpha)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить изображение альфа для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `alpha` | `Real` | Обязательный | Значение альфа-изображение для установки элемента последовательности |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the image alpha for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`alpha` — The image alpha value to set the sequence element to

</details>

**Особенности применения**

- Этот код устанавливает альфа-значение элемента последовательности, хранящегося в переменной my_sequence_element-0.6.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5b6cd81b5fb1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_alpha.htm)

## layer_sequence_angle

`layer_sequence_angle(sequence_element_id, angle)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить угол вращения данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `angle` | `Real` | Обязательный | Новый угол поворота элемента последовательности |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the angle of rotation for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`angle` — The new angle to rotate the sequence element to

</details>

**Особенности применения**

- Если в вашей последовательности есть какие-либо примеры объекта, эти примеры объекта не должны изменять свои image_xscale / image_yscale / image_angle / x / y переменные, поскольку они будут переписаны, когда последовательность обновляет каждый шаг после начала игры. Вы можете проверить in_sequence и только обновить свойства такого объекта, когда эта переменная равна false.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-beb6b35c3d5b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_angle.htm)

## layer_sequence_blend

`layer_sequence_blend(sequence_element_id, blend)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить смесь изображения для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `blend` | `Constant.Color` | Обязательный | Цвет, который смешивает элемент последовательности с |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the image blend for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`blend` — The colour to blend the sequence element with

</details>

**Особенности применения**

- Этот код устанавливает смешанный цвет всех элементов последовательности на существующем слое под названием "Assets" - красный.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c4a880301ca9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_blend.htm)

## layer_sequence_create

`layer_sequence_create(layer_id, x, y, sequence_id)` → `Id.SequenceElement`

**Статус** — Pure=`false`.

С помощью функции можно создать объектный пример параметра последовательности на данном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение уровня объекта для цели |
| `x` | `Real` | Обязательный | Положение x в комнате для создания последовательности в |
| `y` | `Real` | Обязательный | У положение в комнате для создания последовательности в |
| `sequence_id` | `Asset.GMSequence` | Обязательный | Идентификатор последовательности для создания, как определено в Asset Browser |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create an instance of a sequence asset on the given layer.

`layer_id` — The unique ID value of the instance layer to target

`x` — The x position in the room to create the sequence at

`y` — The y position in the room to create the sequence at

`sequence_id` — The sequence ID to create, as defined in the Asset Browser

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Все примеры объекта, созданные для дорожок объекта, создаются на том же слое, что и случай последовательности объекта.
- Следует отметить, что если последовательность содержит какие-либо дорожки объекта, то их объекты будут созданы сразу же после создания самого элемента последовательности, независимо от того, где ключи от их активов размещены на листе Dope.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-334e1f86406a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_create.htm)

## layer_sequence_destroy

`layer_sequence_destroy(sequence_element_id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно уничтожить (выбрать из комнаты) элемент последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can destroy (remove from the room) a sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете ID последовательности, возвращаемый на layer_sequence_create() или с помощью одной из функций элемента слоя, и последовательность будет уничтожена.
- Функция освобождает последовательность объекта struct и все строки под ним.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-037390bec4fb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_destroy.htm)

## layer_sequence_exists

`layer_sequence_exists(layer_id, sequence_element_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли элемент последовательности на данном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственный идентификатор или название слоя для проверки |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a sequence element exists on the given layer.

`layer_id` — The unique ID or name of the layer to check

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c5150b20b18b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_exists.htm)

## layer_sequence_get_angle

`layer_sequence_get_angle(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущий угол данного элемента последовательности в комнате игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current angle of the given sequence element in the game room.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Углы возвращаются в градусах, 0о вправо, 90° вверх, 180o влево и 270o вниз.
- Вы поставляете ID последовательности, как вернули на layer_sequence_create или на одну из функций элемента слоя, и функция возвращает свой текущий угол в комнате игры.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7c568fec3893) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_angle.htm)

## layer_sequence_get_headdir

`layer_sequence_get_headdir(sequence_element_id)` → `Constant.SequenceDirection`

**Статус** — Pure=`true`.

Эта функция возвращает текущее направление игры данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current playhead direction of the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и функция возвращает свое текущее направление, которое будет одной из констант, перечисленных ниже.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0fbb6fd1b239) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headdir.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headdir.htm)

## layer_sequence_get_headpos

`layer_sequence_get_headpos(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение игры (текущий рамный элемент игры) данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current playhead position (the current frame the playhead is on) of the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и функция возвращает свое текущее положение воспроизведения.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5fe2eb0edbf8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headpos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headpos.htm)

## layer_sequence_get_instance

`layer_sequence_get_instance(sequence_element_id)` → `Struct.SequenceInstance`

**Статус** — Pure=`true`.

Эта функция возвращает случай последовательности объекта struct для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the sequence instance struct for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и функция возвращает свой случай последовательности объекта struct.
- Вы можете узнать больше о формате объекта последовательности struct на странице Объекта Последовательности.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-319fc42fda9b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_instance.htm)

## layer_sequence_get_length

`layer_sequence_get_length(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает длину последовательности, на которую указывают данные элементы последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the length of the sequence referenced by the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или одним из функций элемента слоя, и функция возвращает длину своей последовательности.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-f267fa615d49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_length.htm)

## layer_sequence_get_sequence

`layer_sequence_get_sequence(sequence_element_id)` → `Struct.Sequence`

**Статус** — Pure=`true`.

Эта функция получает объект последовательности, на который указывают данные элементы последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the sequence object referenced by the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и функция возвращает свой объект последовательности struct.
- Вы можете узнать больше о формате объекта последовательности struct на странице Объекта Последовательности.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9d6b70bb9155) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_sequence.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_sequence.htm)

## layer_sequence_get_speedscale

`layer_sequence_get_speedscale(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую шкалу скорости воспроизведения данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current playback speed scale of the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и возвращает свою текущую шкалу скорости воспроизведения.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-eef09024dc05) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_speedscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_speedscale.htm)

## layer_sequence_get_x

`layer_sequence_get_x(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее x положение в комнате игры для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current x position in the game room for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и он возвращает текущее x положение в комнате игры для последовательности.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d89e1dbbf80e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_x.htm)

## layer_sequence_get_xscale

`layer_sequence_get_xscale(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую шкалу по оси x данного элемента последовательности в комнате игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current scale along the x axis of the given sequence element in the game room.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и он возвращает текущую шкалу по оси x элемента последовательности в комнате игры.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-19bc30072e03) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_xscale.htm)

## layer_sequence_get_y

`layer_sequence_get_y(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение y в комнате игры для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current y position in the game room for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и он возвращает текущее положение y в комнате игры для последовательности.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-955e3ef47eb2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_y.htm)

## layer_sequence_get_yscale

`layer_sequence_get_yscale(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую шкалу по оси y данного элемента последовательности в комнате игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current scale along the y axis of the given sequence element in the game room.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и он возвращает текущую шкалу по оси y элемента последовательности в комнате игры.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ff327ac239ec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_yscale.htm)

## layer_sequence_headdir

`layer_sequence_headdir(sequence_element_id, direction)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить направление для данной последовательности воспроизведения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `direction` | `Constant.SequenceDirection` | Обязательный | Направление плей-хед, постоянная, перечисленная выше |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the direction for the given sequence playhead.

`sequence_element_id` — The unique ID value of the sequence element to target

`direction` — The playhead direction, a constant, listed above

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-73d416abc12b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headdir.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headdir.htm)

## layer_sequence_headpos

`layer_sequence_headpos(sequence_element_id, position)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить положение воспроизведения элемента последовательности в определённую рамку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `position` | `Real` | Обязательный | Положение в последовательности (в кадрах) для установки положения воспроизведения (может быть десятичным значением) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the playhead position of a sequence element to a specific frame.

`sequence_element_id` — The unique ID value of the sequence element to target

`position` — The position within the sequence (in frames) to set the playhead position to (can be a decimal value)

</details>

**Особенности применения**

- Такое положение головы не остановит воспроизведение, и последовательность просто продолжится с новой позиции игры, если она не будет приостановлена.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2eff37c1888f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headpos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headpos.htm)

## layer_sequence_is_finished

`layer_sequence_is_finished(sequence_element_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, закончила ли заданная последовательность.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether the given sequence has finished playing.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это применимо только в том случае, если последовательность не установлена для петли или пинг-понга в режиме воспроизведения.
- Вы поставляете ID последовательности, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и он проверяет, закончила ли последовательность игру или нет, возвращает true, если нет, false, если нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0ebf327bd445) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_finished.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_finished.htm)

## layer_sequence_is_paused

`layer_sequence_is_paused(sequence_element_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, не является ли в данный момент последовательность приостановленной.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether the given sequence is currently paused.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Вы поставляете элемент последовательности ID, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и он проверяет, является ли последовательность в данный момент приостановленной или нет, возвращая true, если она приостановлена, false, если нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-bf25e65e2113) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_paused.htm)

## layer_sequence_pause

`layer_sequence_pause(sequence_element_id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно остановить воспроизведение данной последовательности. Функция будет блокировать последовательность до тех пор, пока вы не начнете воспроизведение снова с помощью функции layer_sequence_play().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can pause the playback of the given sequence. The function will pause the sequence until you begin playback again using the function layer_sequence_play().

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d5bd28b9375c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_pause.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_pause.htm)

## layer_sequence_play

`layer_sequence_play(sequence_element_id)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно запустить воспроизведение данной последовательности. Функция будет играть последовательность, которая затем вы можете сделать паузу, если потребуется, используя функцию layer_sequence_pause().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can start the playback of the given sequence. The function will play the sequence, which you can then pause if required using the function layer_sequence_pause().

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

**Особенности применения**

- Если в вашей последовательности есть какие-либо примеры объекта, эти примеры объекта не должны изменять свои image_xscale / image_yscale / image_angle / x / y переменные, поскольку они будут переписаны, когда последовательность обновляет каждый шаг после начала игры. Вы можете проверить in_sequence и только обновить свойства такого объекта, когда эта переменная равна false.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-148d3ec976fe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_play.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_play.htm)

## layer_sequence_speedscale

`layer_sequence_speedscale(sequence_element_id, speedscale)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить скорость воспроизведения данной последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `speedscale` | `Real` | Обязательный | Шкала скорости для использования (множитель), по умолчанию составляет 1 |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the playback speed of the given sequence.

`sequence_element_id` — The unique ID value of the sequence element to target

`speedscale` — The speed scale to use (a multiplier), default is 1

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-07915ab54849) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_speedscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_speedscale.htm)

## layer_sequence_x

`layer_sequence_x(sequence_element_id, pos_x)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить положение вдоль оси X (горизонтальная) комнаты для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `pos_x` | `Real` | Обязательный | Положение X для перевода элемента последовательности в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the position along the X (horizontal) axis of the room for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`pos_x` — The X position to move the sequence element to

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2072b7c0c9bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_x.htm)

## layer_sequence_xscale

`layer_sequence_xscale(sequence_element_id, xscale)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить X шкалу для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `xscale` | `Real` | Обязательный | Новое значение шкалы оси Х, применяемое к элементу последовательности |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the X scale for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`xscale` — The new X axis scale value to apply to the sequence element

</details>

**Особенности применения**

- Если в вашей последовательности есть какие-либо примеры объекта, эти примеры объекта не должны изменять свои image_xscale / image_yscale / image_angle / x / y переменные, поскольку они будут переписаны, когда последовательность обновляет каждый шаг после начала игры. Вы можете проверить in_sequence и только обновить свойства такого объекта, когда эта переменная равна false.
- Очень важно отметить, что применение неравномерного масштабирования (например: масштабирование оси Х на 3 и оси Y на 2) к последовательности элементов, которые содержат любой экземпляр объекта, использующий вращение, может вызвать проблемы с рисунком объекта, столкновениями, выемкой и многими другими вещами.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d52e228d25ff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_xscale.htm)

## layer_sequence_y

`layer_sequence_y(sequence_element_id, pos_y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить положение вдоль оси Y (вертикальной) комнаты для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `pos_y` | `Real` | Обязательный | Y положение для перемещения элемента последовательности в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the position along the Y (vertical) axis of the room for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`pos_y` — The Y position to move the sequence element to

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3f1e3dd72d97) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_y.htm)

## layer_sequence_yscale

`layer_sequence_yscale(sequence_element_id, yscale)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить Y-шариф для данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |
| `yscale` | `Real` | Обязательный | Новое значение шкалы оси Y, применяемое к элементу последовательности |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the Y scale for the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

`yscale` — The new Y axis scale value to apply to the sequence element

</details>

**Особенности применения**

- Если в вашей последовательности есть какие-либо примеры объекта, эти примеры объекта не должны изменять свои image_xscale / image_yscale / image_angle / x / y переменные, поскольку они будут переписаны, когда последовательность обновляет каждый шаг после начала игры. Вы можете проверить in_sequence и только обновить свойства такого объекта, когда эта переменная равна false.
- Очень важно отметить, что применение неравномерных масштабов (например: масштабирование оси Х на 3 и оси Y на 2) к последовательности элементов, которые содержат любой экземпляр объекта, использующий вращение, может вызвать проблемы с рисунком объекта, столкновениями, выемкой и многими другими вещами.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6cbbd5b5351d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_yscale.htm)

## layer_set_fx

`layer_set_fx(layer_name_or_id, filter_or_effect)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для отнесения FX struct к комнатному слою.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_name_or_id` | `String,Id.Layer` | Обязательный | Название или идентификатор слоя для модификации |
| `filter_or_effect` | `Struct.Fx` | Обязательный | FX struct - модификация |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to assign an FX struct to a Room Layer.

`layer_name_or_id` — The name or ID of the layer to modify

`filter_or_effect` — The FX struct to modify

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Назвать эту функцию на корневом уровне сценария ничего не сделает, поскольку сценарии исполняются до первого зала нагрузки. Вы можете установить целевую комнату сначала, а затем назвать эту функцию.
- Если вы указываете слой, который не является фильтром/Эффектным слоем, а относится к другому типу (например, предметный слой, слой активов, слой тилевого слоя и т.д.), то эффект будет применен как к содержимому этого слоя, так и к любым слоям под ним.
- Если указанный слой уже имеет присвоенный ему FX struct, он будет заменен новым.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a6598bb4476e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_set_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_set_fx.htm)

## layer_set_target_room

`layer_set_target_room(room)` → `Undefined`

**Статус** — Pure=`false`.

Когда вы называете эту функцию, вы говорите GameMaker, что все дополнительные функции слоя должны быть приложены к данной комнате. Обратите внимание, что эта функция может использоваться только в других комнатах, кроме текущей комнаты, и разработана таким образом, чтобы вы могли добавлять/смещать слои и элементы слоя в другие комнаты, помимо комнаты, которая сейчас работает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `room` | `Asset.GMRoom` | Обязательный | Комната для всех дополнительных функций слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

When you call this function you are telling GameMaker that all further layer functions should be applied to the given room. Note that this function can only be used on rooms other than the current room, and is designed so that you can add/remove layers and layer elements to rooms other than the room that is currently running.

`room` — The room to target for all further layer functions

</details>

**Особенности применения**

- ПРИ НАцеливании на другую комнату, вы можете использовать все обычные функции слоя, за исключением того, что вы не можете создавать объекты с использованием instance_create_layer или instance_create_depth, и слой не будет функционировать layer_add_instance.
- ПРИМЕЧАНИЕ Это изменит поведение layer_get_all, и более подробную информацию см. на титульной странице.
- Когда вы закончите добавлять слои или элементы слоя в комнату, позвоните в функцию layer_reset_target_room, чтобы перезагрузить цель комнаты, или назовите эту функцию снова аргументом -1.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2b5647968aae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_target_room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_target_room.htm)

## layer_set_visible

`layer_set_visible(layer_id, visible)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно перевернуть видимость слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `visible` | `Bool` | Обязательный | Должен ли слой быть видимым (true) или нет (false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can toggle the visibility of a layer.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`visible` — Whether the layer should be visible (true) or not (false)

</details>

**Особенности применения**

- Когда слой невидим, не будет нарисовано ничего, что было бы отнесено к слою, и если бы любой объект был отнесен к слою, то они даже не будут запускать свой рисунок (так же, как если бы вы установили экземпляр объекта с переменной, видимой до false).
- При отключении видимости слоя UI все включенные в него значки объекта отключаются, т.е. они не будут управлять ни одним из своих событий до тех пор, пока слой не будет вновь виден.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1947e0351ed7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_visible.htm)

## layer_shader

`layer_shader(layer_id, shader)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно присвоить элемент программы GPU любому определенному слою, и тогда слой будет передан с помощью этой программы GPU. Программа GPU также повлияет на любые другие графические элементы, нарисованные на этом слое, такие как sprite status или картонные карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `shader` | `Asset.GMShader` | Обязательный | Индекс программы GPU для отнесения к слою |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a shader asset to any given layer and the layer will then be rendered using that shader. The shader will also affect any other graphic elements drawn on that layer, like sprite assets or tile maps.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`shader` — The shader index to assign to the layer

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Данная функция не предназначена для вызова в ходе каких-либо Draw или Step мероприятий, а скорее должна вызываться только в начале комнаты в Кодексе создания комнат или в Create события/Room Start события объекта.
- Вы поставляете либо идентификатор слоя, либо название слоя (как струна - это будет иметь эффект эффективности), вместе с программой GPU для использования.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8e5c526472ef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_shader.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_shader.htm)

## layer_sprite_alpha

`layer_sprite_alpha(sprite_element_id, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует альфа-(транспарентность) изображения на уровне активов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `alpha` | `Real` | Обязательный | Альфа для спрайта изображения, от 0 до 1 (по умолчанию 1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the alpha (transparency) of the sprite on the asset layer.

`sprite_element_id` — The unique ID value of the sprite element to change

`alpha` — The alpha for sprite sprite, from 0 to 1 (default is 1)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-88f94b30da4c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_alpha.htm)

## layer_sprite_angle

`layer_sprite_angle(sprite_element_id, angle)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить угол для данного элемента спрайта изображения на слое. Если вы установите значение, превышающее 360, то это будет петлю, чтобы привести его в диапазон 0-359.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `angle` | `Real` | Обязательный | Угол изображения спрайта (по умолчанию 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the angle for the given sprite element on a layer. If you set a value greater than 360 this will be looped to bring it within the 0 - 359 range.

`sprite_element_id` — The unique ID value of the sprite element to change

`angle` — The angle of the sprite (default is 0)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2135a06def8c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_angle.htm)

## layer_sprite_blend

`layer_sprite_blend(sprite_element_id, blend)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает цвет смеси (или "tint") данного элемента изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `blend` | `Constant.Color` | Обязательный | Цвет для смешивания с изображением спрайта (по умолчанию c_white) |

Подсказка имён компилятора — `layer_sprite_blend(sprite_element_id,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the blend colour (or "tint") of the given sprite element.

`sprite_element_id` — The unique ID value of the sprite element to change

`blend` — The colour to blend with the sprite sprite (default is c_white)

</details>

**Особенности применения**

- По умолчанию значение составляет -1 (что представляет собой константу c_white, которая также может использоваться).
- Вы даете ID спрайта элемента изображения (который вы получаете, когда вы создаёте элемент спрайта с использованием layer_sprite_create или когда вы используете функцию layer_sprite_get_id) и затем устанавливает цвет смеси для использования.
- Просьба обратить внимание на то, что вам следует попытаться ограничить смешивание на платформе HTML5 (если не использовать веб-GL), поскольку каждое смешанное спрайтное изображение должно быть схвачено отдельно, и поэтому наличие многих смешанных спрайтных изображений может отрицательно сказаться на производительности (вы также можете установить размер кэша с помощью функции sprite_set_cache_size).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2e983b597363) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_blend.htm)

## layer_sprite_change

`layer_sprite_change(sprite_element_id, sprite_index)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить актив спрайта изображения, присвоенный данному элементу спрайта изображения на слое. Обратите внимание, что вы можете присвоить значение -1 как новый индекс спрайта и не будет показан спрайтного изображения, хотя элемент все еще будет существовать и может быть вновь изменен позже.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `sprite_index` | `Asset.GMSprite` | Обязательный | Новый индекс изображения для использования |

Подсказка имён компилятора — `layer_sprite_change(sprite_element_id,sprite)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the sprite asset assigned to a given sprite element on a layer. Note that you can assign a value of -1 as the new sprite index and no sprite will be shown, although the element will still exist and can still be changed again later.

`sprite_element_id` — The unique ID value of the sprite element to change

`sprite_index` — The new sprite index to use

</details>

**Особенности применения**

- Вы даете ID спрайта элемента изображения (который вы получаете, когда вы создаёте элемент спрайта с использованием layer_sprite_create или когда вы используете функцию layer_sprite_get_id), и затем поставляете элемент спрайта снимка индекса изображения будет изменено.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-97cfab51cc47) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_change.htm)

## layer_sprite_create

`layer_sprite_create(layer_id, x, y, sprite)` → `Id.SpriteElement`

**Статус** — Pure=`false`.

С помощью функции можно присвоить спрайтному элементу изображения слой для использования в вашем проекте.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели |
| `x` | `Real` | Обязательный | Положение для использования x |
| `y` | `Real` | Обязательный | Положение y, которое следует использовать |
| `sprite` | `Asset.GMSprite` | Обязательный | Используемый индекс изображения спрайта |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a sprite asset to a layer to be used in your project.

`layer_id` — The unique ID value of the layer to target

`x` — The x position to use

`y` — The y position to use

`sprite` — The sprite index to be used

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-05e80d846331) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_create.htm)

## layer_sprite_destroy

`layer_sprite_destroy(sprite_element_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожит данный элемент спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение изображения спрайта, которое должно быть уничтожено |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will destroy the given sprite element.

`sprite_element_id` — The unique ID value of the sprite to be destroyed

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e2e5c2e6d18d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_destroy.htm)

## layer_sprite_exists

`layer_sprite_exists(layer_id, sprite_element_id)` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы проверить, существует ли элемент спрайта изображения на данном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check and see if a sprite element exists on any given layer.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`sprite_element_id` — The unique ID value of the sprite element to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Данная функция работает в пределах текущей целевой комнаты - по умолчанию комната, в которой она называется, - которая может быть установлена с помощью функции layer_set_target_room().

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-157a723cfafa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_exists.htm)

## layer_sprite_get_alpha

`layer_sprite_get_alpha(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения альфа-значения элемента спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the alpha value of the sprite element.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cb21c9188e05) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_alpha.htm)

## layer_sprite_get_angle

`layer_sprite_get_angle(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для получения текущего угла для элемента спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current angle for the sprite element.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-f3a250ce5b89) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_angle.htm)

## layer_sprite_get_blend

`layer_sprite_get_blend(sprite_element_id)` → `Constant.Color`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения смешанного цвета элемента спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the blend colour of the sprite element.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ee7fd6a65d71) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_blend.htm)

## layer_sprite_get_id

`layer_sprite_get_id(layer_id, sprite_element_name)` → `Id.SpriteElement`

**Статус** — Pure=`true`.

Функция служит для извлечения уникального идентификационного значения спрайта элемента изображения на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели |
| `sprite_element_name` | `String` | Обязательный | Уникальное название элемента спрайта на слое, как определено в Room Editor |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID value of a sprite element on a layer.

`layer_id` — The unique ID value of the layer to target

`sprite_element_name` — The unique name of the sprite element on the layer as defined in the Room Editor

</details>

**Особенности применения**

- Заметьте, что эта функция специально предназначена для использования с sprite изображениями, которые были добавлены в IDE на уровне актива, и если вы добавляете sprite изображения к слою через код, используя функцию layer_sprite_create(), то ID, возвращенный этой функцией, должен использоваться для всех будущих ссылок (так как этот элемент sprite изображения не будет иметь имени для этой функции).
- Если указанный слой не существует, или данный элемент спрайтного изображения не может быть найден, функция возвращается -1.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-5ac78abd55b6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_id.htm)

## layer_sprite_get_index

`layer_sprite_get_index(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для получения текущего значения индекса изображения элемента спрайта. Функция будет возвращена -1, если либо элемент спрайтного изображения не существует, либо элемент не имеет действительного спрайта, присвоенного ему.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current image index value of the sprite element. The function will return -1 if either the sprite element doesn't exist or the element doesn't have a valid sprite assigned to it.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6fd000707747) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_index.htm)

## layer_sprite_get_speed

`layer_sprite_get_speed(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущего значения мультипликатора скорости элемента спрайта изображения. По умолчанию значение равно 1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current speed multiplier value of the sprite element. Default value is 1.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-73ab8ec61d2c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_speed.htm)

## layer_sprite_get_sprite

`layer_sprite_get_sprite(sprite_element_id)` → `Asset.GMSprite`

**Статус** — Pure=`true`.

Функция служит для получения текущего sprite Index of the sprite элемента изображения. Если элемент не имеет sprite изображения, функция вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current sprite index of the sprite element. If the element has no sprite assigned, the function will return -1.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3f1ef50dc194) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_sprite.htm)

## layer_sprite_get_x

`layer_sprite_get_x(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для определения положения x элемента спрайта изображения в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the x position of the sprite element in the room.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-fdf966ae1c5c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_x.htm)

## layer_sprite_get_xscale

`layer_sprite_get_xscale(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения множителя текущей шкалы по оси x для элемента спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current scale multiplier along the x axis for the sprite element.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-94937bb13e62) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_xscale.htm)

## layer_sprite_get_y

`layer_sprite_get_y(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для определения положения y элемента спрайта изображения в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the y position of the sprite element in the room.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-03996d88cc5b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_y.htm)

## layer_sprite_get_yscale

`layer_sprite_get_yscale(sprite_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения множителя текущей шкалы вдоль оси y для элемента спрайта изображения. Функция возвращает реальное значение для шкалы y, где 1 не является масштабом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение элемента спрайта изображения для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current scale multiplier along the y axis for the sprite element. The function will return a real value for the y scale, where 1 is no scaling.

`sprite_element_id` — The unique ID value of the sprite element to get the information from

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-f2070daeaf7a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_yscale.htm)

## layer_sprite_index

`layer_sprite_index(sprite_element_id, index)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установления индекса изображения sprite, который имеет несколько анимационных рам на слое. Если вы устанавливаете значение вне диапазона анимационных рам, то индекс изображения будет вращаться вокруг.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для установки |
| `index` | `Real` | Обязательный | Индекс изображения, используемый для спрайта изображения |

Подсказка имён компилятора — `layer_sprite_index(sprite_element_id,image_index)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the image index of a sprite asset which has multiple sub-images on a layer. If you set a value outside of the range of sub-images, then the image index will loop around.

`sprite_element_id` — The unique ID value of the sprite element to set

`index` — The image index to use for the sprite

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6eb914a9ceb1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_index.htm)

## layer_sprite_speed

`layer_sprite_speed(sprite_element_id, speed)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения скорости анимирующего изображения, которое было присвоено элементу спрайтного изображения. Если использованное изображение не имеет анимационных рамок, эта функция не будет иметь никакого эффекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `speed` | `Real` | Обязательный | Множитель скорости/значение, используемое для данного элемента |

Подсказка имён компилятора — `layer_sprite_speed(sprite_element_id,image_speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the speed of an animating image that has been assigned to a sprite element. If the sprite used has no sub-images, this function will have no effect.

`sprite_element_id` — The unique ID value of the sprite element to change

`speed` — The speed multiplier/value to use for the element

</details>

**Особенности применения**

- Вы даете ID спрайта элемента изображения (который вы получаете, когда вы создаёте элемент спрайта изображения с использованием layer_sprite_create или когда вы используете функцию layer_sprite_get_id), и затем устанавливает скорость анимации.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-25783971467e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_speed.htm)

## layer_sprite_x

`layer_sprite_x(sprite_element_id, x)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует положение вдоль оси x комнаты элемента изображения актива на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `x` | `Real` | Обязательный | Положение x для изображения спрайта |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the position along the x-axis of the room of the asset sprite element on the layer.

`sprite_element_id` — The unique ID value of the sprite element to change

`x` — The x position for the sprite

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-47be8278877c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_x.htm)

## layer_sprite_xscale

`layer_sprite_xscale(sprite_element_id, xscale)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, должен ли данный элемент изображения спрайте на слое быть увеличен вдоль оси х или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `xscale` | `Real` | Обязательный | Значение x-шкаля (неисполнение является 1) |

Подсказка имён компилятора — `layer_sprite_xscale(sprite_element_id,scale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether the given sprite element on a layer should be scaled along the x axis or not.

`sprite_element_id` — The unique ID value of the sprite element to change

`xscale` — The xscale value (default is 1)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-4d4220bff270) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_xscale.htm)

## layer_sprite_y

`layer_sprite_y(sprite_element_id, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует положение вдоль оси y комнаты элемента изображения актива на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `y` | `Real` | Обязательный | Положение y для изображения спрайта |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the position along the y-axis of the room of the asset sprite element on the layer.

`sprite_element_id` — The unique ID value of the sprite element to change

`y` — The y position for the sprite

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a49e39b0ac39) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_y.htm)

## layer_sprite_yscale

`layer_sprite_yscale(sprite_element_id, yscale)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, должен ли данный элемент изображения спрайте на слое растянуться вдоль оси y или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite_element_id` | `Id.SpriteElement` | Обязательный | Уникальное идентификационное значение спрайта элемента изображения для изменения |
| `yscale` | `Real` | Обязательный | Значение y (по умолчанию 1) |

Подсказка имён компилятора — `layer_sprite_yscale(sprite_element_id,scale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether the given sprite element on a layer should be scaled along the y axis or not.

`sprite_element_id` — The unique ID value of the sprite element to change

`yscale` — The yscale value (default is 1)

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8ff08ef0fc9d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_yscale.htm)

## layer_text_alpha

`layer_text_alpha(text_element_id, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует альфа-(транспарентность) текстового элемента, относящегося к уровню активов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `alpha` | `Real` | Обязательный | Альфа для текстового элемента с 0 до 1 (неисполнение является 1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the alpha (transparency) of the text element on the asset layer.

`text_element_id` — The unique ID value of the text element to change

`alpha` — The alpha for text element, from 0 to 1 (default is 1)

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Активы, и его альфа.
- Он рассчитывает значение между течением и целью альфа, двигая текущую альфа 10% (0,1) к цели.
- Наконец, он применяет к элементу новый альфа.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c9191da6559e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_alpha.htm)

## layer_text_angle

`layer_text_angle(text_element_id, angle)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить угол для данного текстового элемента на слое. Если вы установите значение, превышающее 360, то это будет петлю, чтобы привести его в диапазон 0-359.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `angle` | `Real` | Обязательный | Угол текста (неисполнение является 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the angle for the given text element on a layer. If you set a value greater than 360 this will be looped to bring it within the 0 - 359 range.

`text_element_id` — The unique ID value of the text element to change

`angle` — The angle of the text element (default is 0)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, а затем его угол.
- Поскольку этот код для Step события, вы должны инициализировать переменную _текст1_id в Create.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-33d170fa7ac6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_angle.htm)

## layer_text_blend

`layer_text_blend(text_element_id, blend)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция изменяет смешанный цвет данного текстового элемента, похожий на image_blend для примера объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `blend` | `Constant.Color` | Обязательный | Цвет для рисования текстового элемента (по умолчанию c_white) |

Подсказка имён компилятора — `layer_text_blend(text_element_id,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function changes the blend colour of the given text element, similar to image_blend for an Object Instance.

`text_element_id` — The unique ID value of the text element to change

`blend` — The colour to draw the text element (default is c_white)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, и его смешанный цвет.
- Он рассчитывает цвет между течением и целевым цветом, двигая текущий цвет 10% (0,1) к цели.
- Наконец, он распространяется на элемент с новым цветом.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-10bdc47df007) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_blend.htm)

## layer_text_charspacing

`layer_text_charspacing(text_element_id, charspacing)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить интервалы между символами данного элемента текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `charspacing` | `Real` | Обязательный | Значение интервала между знаками (по умолчанию 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the character spacing of the given text element.

`text_element_id` — The unique ID value of the text element to change

`charspacing` — The character spacing value (default is 0)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, получает значение интервала между символами и применяет его обратно, увеличенное на 2.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a23047f8f631) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_charspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_charspacing.htm)

## layer_text_create

`layer_text_create(layer_id, x, y, font, text)` → `Id.TextElement`

**Статус** — Pure=`false`.

С помощью функции можно создать новый текстовый элемент на указанном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели |
| `x` | `Real` | Обязательный | Положение для использования x |
| `y` | `Real` | Обязательный | Положение y, которое следует использовать |
| `font` | `Asset.GMFont` | Обязательный | Используемый шрифт |
| `text` | `String` | Обязательный | Текстовая строка, которую следует показать |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new text element on the specified layer.

`layer_id` — The unique ID value of the layer to target

`x` — The x position to use

`y` — The y position to use

`font` — The font to be used

`text` — The text string to be displayed

</details>

**Особенности применения**

- Функция возвращается -1, если данный слой не существует.
- Это создает новый текстовый элемент в слое Активы, в позиции объекта, с использованием шрифта Font1.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8a6b734ed007) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_create.htm)

## layer_text_destroy

`layer_text_destroy(text_element_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожит данный элемент текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста, подлежащего уничтожению |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will destroy the given text element.

`text_element_id` — The unique ID value of the text element to be destroyed

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя активов.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-4ebc95042c94) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_destroy.htm)

## layer_text_exists

`layer_text_exists(layer_id, text_element_id)` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для проверки и проверки наличия текстового элемента на каком-либо конкретном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check and see if a text element exists on any given layer.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`text_element_id` — The unique ID value of the text element to check

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя активов.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-de2c168ef58e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_exists.htm)

## layer_text_font

`layer_text_font(text_element_id, font)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить параметр шрифта, присвоенный данному текстовому элементу на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `font` | `Asset.GMFont` | Обязательный | Новый шрифт для использования |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the font asset assigned to a given text element on a layer.

`text_element_id` — The unique ID value of the text element to change

`font` — The new font to use

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, а затем его шрифт.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-700b58a0e4c1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_font.htm)

## layer_text_frameh

`layer_text_frameh(text_element_id, height)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить высоту рамы данного элемента текста. Это влияет на вертикальное соединение текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `height` | `Real` | Обязательный | Значение высоты рамы (по умолчанию составляет -1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the height of the frame of the given text element. This affects vertical alignment of the text.

`text_element_id` — The unique ID value of the text element to change

`height` — The frame height value (default is -1)

</details>

**Особенности применения**

- Это получает идентификатор текста текста текста элемента 1 из слоя Активы, затем устанавливает его ширину рамы вдвое размера комнаты, а высоту рамы - 64.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a3f7a8c338dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_frameh.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_frameh.htm)

## layer_text_framew

`layer_text_framew(text_element_id, width)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить ширину рамы данного текстового элемента. Это влияет на окраску только при включении обмотки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `width` | `Real` | Обязательный | Значение ширины рамы (по умолчанию составляет -1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the width of the frame of the given text element. This only affects rendering when wrapping is enabled.

`text_element_id` — The unique ID value of the text element to change

`width` — The frame width value (default is -1)

</details>

**Особенности применения**

- Это получает идентификатор текста текста текста элемента 1 из слоя Активы, затем устанавливает его ширину рамы вдвое размера комнаты, а высоту рамы - 64.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8b9e601d8e32) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_framew.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_framew.htm)

## layer_text_get_alpha

`layer_text_get_alpha(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения альфа-значения текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the alpha value of the text element.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Активы, и его альфа.
- Он рассчитывает значение между течением и целью альфа, двигая текущую альфа 10% (0,1) к цели.
- Наконец, он применяет к элементу новый альфа.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8874570d3eb8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_alpha.htm)

## layer_text_get_angle

`layer_text_get_angle(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения угла вращения текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the rotation angle of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, а затем его угол.
- Поскольку этот код для Step события, вы должны инициализировать переменную _текст1_id в Create.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-88be2d51cb02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_angle.htm)

## layer_text_get_blend

`layer_text_get_blend(text_element_id)` → `Constant.Color`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения смешанного цвета текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the blend colour of the text element.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, и его смешанный цвет.
- Он рассчитывает цвет между течением и целевым цветом, двигая текущий цвет 10% (0,1) к цели.
- Наконец, он распространяется на элемент с новым цветом.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-470368b4c32d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_blend.htm)

## layer_text_get_charspacing

`layer_text_get_charspacing(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения интервалов между символами текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the character spacing of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, получает значение интервала между символами и применяет его обратно, увеличенное на 2.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3807aefa6630) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_charspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_charspacing.htm)

## layer_text_get_font

`layer_text_get_font(text_element_id)` → `Asset.GMFont`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения ссылки на шрифт актива текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the font asset reference of the text element.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, а затем его шрифт.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-37405a78a5f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_font.htm)

## layer_text_get_frameh

`layer_text_get_frameh(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения высоты рамы текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the height of the frame of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста текста элемента1 из слоя Активы, затем получает его текстовое положение (путем вычитания исходного элемента из его положения X/Y) и его ширину и высоту рамы.
- Затем он рисует синий круглый прямоугольник, который покрывает всю раму.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ee6b7e5af46f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_frameh.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_frameh.htm)

## layer_text_get_framew

`layer_text_get_framew(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения ширины рамы текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the width of the frame of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста текста элемента1 из слоя Активы, затем получает его текстовое положение (путем вычитания исходного элемента из его положения X/Y) и его ширину и высоту рамы.
- Затем он рисует синий круглый прямоугольник, который покрывает всю раму.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d88138008909) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_framew.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_framew.htm)

## layer_text_get_halign

`layer_text_get_halign(text_element_id)` → `Constant.TextAlign`

**Статус** — Pure=`true`.

Эта функция может использоваться для горизонтального согласования текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the horizontal alignment of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это возвращает одну из следующих постоянных:
- Это получает идентификатор текста текста элемента 1 из слоя Активы, и хранит горизонтальные и вертикальные корректировки в переменных, прежде чем изменять регулировку.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7d774228bf12) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_halign.htm)

## layer_text_get_id

`layer_text_get_id(layer_id, text_element_name)` → `Id.TextElement`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения уникального идентификационного значения текстового элемента на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели |
| `text_element_name` | `String` | Обязательный | Уникальное название элемента текста на слое, как определено в Room Editor |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID value of a text element on a layer.

`layer_id` — The unique ID value of the layer to target

`text_element_name` — The unique name of the text element on the layer as defined in the Room Editor

</details>

**Особенности применения**

- Вы должны предоставить слой для проверки (слои UI также приняты), и название текстового элемента, установленного в Room Editor, как строки:
- Это получает идентификатор текста текста элемента 1 из слоя активов.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c312f864905c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_id.htm)

## layer_text_get_linespacing

`layer_text_get_linespacing(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения промежутков между линиями текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the line spacing of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, получает значение дальности линии и применяет его обратно, увеличенное на 4.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6f31f1fbfee7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_linespacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_linespacing.htm)

## layer_text_get_origin

`layer_text_get_origin(text_element_id)` → `Constant.TextOrigin`

**Статус** — Pure=`true`.

Функция служит для получения значения рамного происхождения текстового элемента в комнате. Вы даете текстовый элемент ID (который вы получаете, когда вы создаете текстовый элемент с использованием функции layer_text_create() или когда вы используете функцию layer_text_get_id()), и функция возвращает значение исходного элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the frame origin value of the text element in the room. You give the text element ID (which you get when you create a text element using layer_text_create() or when you use the function layer_text_get_id()), and the function will return the origin value.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, и хранит его значение для основы происхождения в новой местной переменной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e2d03a3439b2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_origin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_origin.htm)

## layer_text_get_paragraphspacing

`layer_text_get_paragraphspacing(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения интервала между пунктами текста в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the paragraph spacing of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, получает значение интервала между его пунктами и применяет его обратно, увеличенное на 4.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3ee6bd07852f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_paragraphspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_paragraphspacing.htm)

## layer_text_get_text

`layer_text_get_text(text_element_id)` → `String`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текстовой строки текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the text string of the text element.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments и возвращает его текстовую строчку.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6712f70e262d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_text.htm)

## layer_text_get_valign

`layer_text_get_valign(text_element_id)` → `Constant.TextAlign`

**Статус** — Pure=`true`.

Эта функция может использоваться для вертикального согласования текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the vertical alignment of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это возвращает одну из следующих постоянных:
- Это получает идентификатор текста текста элемента 1 из слоя Активы, и хранит горизонтальные и вертикальные корректировки в переменных, прежде чем изменять регулировку.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-fc0d0cb34a69) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_valign.htm)

## layer_text_get_wrap

`layer_text_get_wrap(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения информации о том, допускается ли упаковка текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get whether wrapping is enabled for the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Активы, и получает оберточное значение булевой.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ed7fb323f163) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrap.htm)

## layer_text_get_wrapmode

`layer_text_get_wrapmode(text_element_id)` → `Constant.TextWrap`

**Статус** — Pure=`true`.

Функция служит для получения режима упаковки текстового элемента в комнате. Вы даете текстовый элемент ID (который вы получаете, когда вы создаете текстовый элемент с использованием функции layer_text_create() или когда вы используете функцию layer_text_get_id()), и функция возвращает статус режима упаковки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the wrapping mode for the text element in the room. You give the text element ID (which you get when you create a text element using layer_text_create() or when you use the function layer_text_get_id()), and the function will return the wrapping mode status.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, и хранит его режим обертки в новой местной переменной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cc45c8fef0f7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrapmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrapmode.htm)

## layer_text_get_x

`layer_text_get_x(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения положения х текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the x position of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, а затем получает X и Y позиции, сохраняя их в struct.
- Затем он проверяет эти координаты, и если они достигают одного конца комнаты, то они устанавливаются на другой конец (например, проходит через правую границу, вы на левой границе и так далее).
- Наконец, он крепит позиции обратно к элементу, добавляя 4 к каждому компоненту, так что он перемещается по каждой кадровой части, двигаясь вниз и правая на 4 пикселя каждый.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9a827074075f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_x.htm)

## layer_text_get_xorigin

`layer_text_get_xorigin(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения x происхождения текстового элемента в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the x origin of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста текста элемента1 из слоя Активы, а затем вычисляет окончательное положение текста, прочитав координаты X/Y элемента и вычитая из них происхождение.
- Затем он нарисовал стрелу в этом положении.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a69cf82787cd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xorigin.htm)

## layer_text_get_xscale

`layer_text_get_xscale(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения шкалы x текстового элемента в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the x scale of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это масштабирует текст элемента, основанный на входе в колесо мыши.
- Затем он получает идентификатор текстового элемента 1 из слоя Активы, и получает его x- и y.
- Поскольку этот код для Step события, вы должны инициализировать переменную _текст1_id в Create.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cb2ddaadb38f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xscale.htm)

## layer_text_get_y

`layer_text_get_y(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для определения положения y текстового элемента в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the y position of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, а затем получает X и Y позиции, сохраняя их в struct.
- Затем он проверяет эти координаты, и если они достигают одного конца комнаты, то они устанавливаются на другой конец (например, проходит через правую границу, вы на левой границе и так далее).
- Наконец, он крепит позиции обратно к элементу, добавляя 4 к каждому компоненту, так что он перемещается по каждой кадровой части, двигаясь вниз и правая на 4 пикселя каждый.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-915670f8609f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_y.htm)

## layer_text_get_yorigin

`layer_text_get_yorigin(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения y происхождения текстового элемента в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the y origin of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это получает идентификатор текста текста текста элемента1 из слоя Активы, а затем вычисляет окончательное положение текста, прочитав координаты X/Y элемента и вычитая из них происхождение.
- Затем он нарисовал стрелу в этом положении.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ffe9ccf6fde9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yorigin.htm)

## layer_text_get_yscale

`layer_text_get_yscale(text_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения шкалы y текстового элемента в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текстового элемента для получения информации от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the y scale of the text element in the room.

`text_element_id` — The unique ID value of the text element to get the information from

</details>

**Особенности применения**

- Это масштабирует текст элемента, основанный на входе в колесо мыши.
- Затем он получает идентификатор текстового элемента 1 из слоя Активы, и получает его x- и y.
- Поскольку этот код для Step события, вы должны инициализировать переменную _текст1_id в Create.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b9f25d62389b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yscale.htm)

## layer_text_halign

`layer_text_halign(text_element_id, alignment)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить горизонтальное расположение данного элемента текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `alignment` | `Constant.TextAlign` | Обязательный | Значение регулировки (по умолчанию равно 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the horizontal alignment of the given text element.

`text_element_id` — The unique ID value of the text element to change

`alignment` — The alignment value (default is 0)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, и хранит горизонтальные и вертикальные корректировки в переменных, прежде чем изменять регулировку.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ba8dafb3a47f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_halign.htm)

## layer_text_linespacing

`layer_text_linespacing(text_element_id, linespacing)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить расстояние между линией данного текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `linespacing` | `Real` | Обязательный | Значение интервала линии (по умолчанию 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the line spacing of the given text element.

`text_element_id` — The unique ID value of the text element to change

`linespacing` — The line spacing value (default is 0)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, получает значение дальности линии и применяет его обратно, увеличенное на 4.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0f41b7f94226) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_linespacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_linespacing.htm)

## layer_text_origin

`layer_text_origin(text_element_id, origin)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете установить рамное начало для данного текстового элемента. Вы даете текстовый элемент ID (который вы получаете, когда вы создаете текстовый элемент с использованием функции layer_text_create() или когда вы используете функцию layer_text_get_id()), а затем устанавливаете значение происхождения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `origin` | `Constant.TextOrigin` | Обязательный | Значение происхождения (неисполнение = 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can set the frame origin for the given text element. You give the text element ID (which you get when you create a text element using layer_text_create() or when you use the function layer_text_get_id()), and then set the origin value.

`text_element_id` — The unique ID value of the text element to change

`origin` — The origin value (default is 0)

</details>

**Особенности применения**

- Вы можете предоставить любую из следующих постоянных:
- Это получает идентификатор текста текста элемента 1 из слоя Активы, и устанавливает его рамку в нижнем центре.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b5d682413265) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_origin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_origin.htm)

## layer_text_paragraphspacing

`layer_text_paragraphspacing(text_element_id, paragraphspacing)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить интервал между пунктами данного элемента текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `paragraphspacing` | `Real` | Обязательный | Значение интервала между пунктами (по умолчанию равно 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the paragraph spacing of the given text element.

`text_element_id` — The unique ID value of the text element to change

`paragraphspacing` — The paragraph spacing value (default is 0)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, получает значение интервала между его пунктами и применяет его обратно, увеличенное на 4.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-564924605118) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_paragraphspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_paragraphspacing.htm)

## layer_text_text

`layer_text_text(text_element_id, text)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить текстовую строку, отведенную данному текстовому элементу на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `text` | `String` | Обязательный | Новая текстовая строка, которую следует показать |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the text string assigned to a given text element on a layer.

`text_element_id` — The unique ID value of the text element to change

`text` — The new text string to be displayed

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments и возвращает его текстовую строчку.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e8511f12f003) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_text.htm)

## layer_text_valign

`layer_text_valign(text_element_id, alignment)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить вертикальное соединение данного элемента текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `alignment` | `Constant.TextAlign` | Обязательный | Значение регулировки (по умолчанию равно 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the vertical alignment of the given text element.

`text_element_id` — The unique ID value of the text element to change

`alignment` — The alignment value (default is 0)

</details>

**Особенности применения**

- Это получает идентификатор текста текста элемента 1 из слоя Активы, и хранит горизонтальные и вертикальные корректировки в переменных, прежде чем изменять регулировку.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b293ce14a318) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_valign.htm)

## layer_text_wrap

`layer_text_wrap(text_element_id, wrap)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, включена ли упаковка для данного текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `wrap` | `Bool` | Обязательный | Верно, если вводится обертка или false, если выключен (по умолчанию false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether wrapping is enabled for the given text element.

`text_element_id` — The unique ID value of the text element to change

`wrap` — True if wrapping is enabled or false if disabled (default is false)

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Активы, и получает оберточное значение булевой.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-761df035818c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrap.htm)

## layer_text_wrapmode

`layer_text_wrapmode(text_element_id, wrapmode)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете установить режим упаковки для данного текстового элемента. Вы предоставляете текстовый элемент ID (который вы получите, когда вы создадите текстовый элемент с использованием функции layer_text_create() или когда вы используете функцию layer_text_get_id()), а затем установите режим упаковки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `wrapmode` | `Constant.TextWrap` | Обязательный | Значение режима упаковки (по умолчанию 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can set the wrapping mode for the given text element. You give the text element ID (which you get when you create a text element using layer_text_create() or when you use the function layer_text_get_id()), and then set the wrapping mode.

`text_element_id` — The unique ID value of the text element to change

`wrapmode` — The wrapping mode value (default is 0)

</details>

**Особенности применения**

- Вы можете предоставить любую из следующих постоянных:
- Это получает идентификатор текста текста элемента 1 из слоя Активы, и устанавливает режим его обмотки на "Split слов".

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8e7ca518801e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrapmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrapmode.htm)

## layer_text_x

`layer_text_x(text_element_id, x)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует положение вдоль оси x помещения текстового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `x` | `Real` | Обязательный | Положение x для текстового элемента |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the position along the x-axis of the room of the text element on the layer.

`text_element_id` — The unique ID value of the text element to change

`x` — The x position for the text element

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, а затем получает X и Y позиции, сохраняя их в struct.
- Затем он проверяет эти координаты, и если они достигают одного конца комнаты, то они устанавливаются на другой конец (например, проходит через правую границу, вы на левой границе и так далее).
- Наконец, он крепит позиции обратно к элементу, добавляя 4 к каждому компоненту, так что он перемещается по каждой кадровой части, двигаясь вниз и правая на 4 пикселя каждый.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3445f6e5d9c5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_x.htm)

## layer_text_xorigin

`layer_text_xorigin(text_element_id, xorigin)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить положение x в месте происхождения данного текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `xorigin` | `Real` | Обязательный | Значение x происхождения (неисполнение равно 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the x position of the origin of the given text element.

`text_element_id` — The unique ID value of the text element to change

`xorigin` — The xorigin value (default is 0)

</details>

**Особенности применения**

- Это схоже с происхождением спрайта и является точкой в элементе, который выступает в качестве "центра" для вращения.
- Это получает идентификатор текстового элемента 1 из слоя Активы, и определяет его положение в позиции объекта.
- Затем он устанавливает свое хродовое происхождение до 0, а y - до 50, так что он выглядит на 50 пикселей выше позиции объекта.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e48ddd5adea8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xorigin.htm)

## layer_text_xscale

`layer_text_xscale(text_element_id, xscale)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, следует ли использовать данный текстовый элемент на слое вдоль оси x или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `xscale` | `Real` | Обязательный | Значение x-шкаля (неисполнение является 1) |

Подсказка имён компилятора — `layer_text_xscale(text_element_id,scale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether the given text element on a layer should be scaled along the x axis or not.

`text_element_id` — The unique ID value of the text element to change

`xscale` — The xscale value (default is 1)

</details>

**Особенности применения**

- Это масштабирует текст элемента, основанный на входе в колесо мыши.
- Затем он получает идентификатор текстового элемента 1 из слоя Активы, и получает его x- и y.
- Поскольку этот код для Step события, вы должны инициализировать переменную _текст1_id в Create.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-59eeeba1496c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xscale.htm)

## layer_text_y

`layer_text_y(text_element_id, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует положение вдоль оси y помещения текстового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `y` | `Real` | Обязательный | Положение у для текстового элемента |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the position along the y-axis of the room of the text element on the layer.

`text_element_id` — The unique ID value of the text element to change

`y` — The y position for the text element

</details>

**Особенности применения**

- Это получает идентификатор текстового элемента 1 из слоя Assessments, а затем получает X и Y позиции, сохраняя их в struct.
- Затем он проверяет эти координаты, и если они достигают одного конца комнаты, то они устанавливаются на другой конец (например, проходит через правую границу, вы на левой границе и так далее).
- Наконец, он крепит позиции обратно к элементу, добавляя 4 к каждому компоненту, так что он перемещается по каждой кадровой части, двигаясь вниз и правая на 4 пикселя каждый.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3acc8175c30a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_y.htm)

## layer_text_yorigin

`layer_text_yorigin(text_element_id, yorigin)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить положение y в месте происхождения данного текстового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `yorigin` | `Real` | Обязательный | Значение y происхождения (неисполнение составляет 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the y position of the origin of the given text element.

`text_element_id` — The unique ID value of the text element to change

`yorigin` — The yorigin value (default is 0)

</details>

**Особенности применения**

- Это схоже с происхождением спрайта и является точкой в элементе, который выступает в качестве "центра" для вращения.
- Это получает идентификатор текстового элемента 1 из слоя Активы, и определяет его положение в позиции объекта.
- Затем он устанавливает свое хродовое происхождение до 0, а y - до 50, так что он выглядит на 50 пикселей выше позиции объекта.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-241e5bf545ee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yorigin.htm)

## layer_text_yscale

`layer_text_yscale(text_element_id, yscale)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить, следует ли использовать данный текстовый элемент на слое вдоль оси y или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text_element_id` | `Id.TextElement` | Обязательный | Единственное идентификационное значение текста для изменения |
| `yscale` | `Real` | Обязательный | Значение y (по умолчанию 1) |

Подсказка имён компилятора — `layer_text_yscale(text_element_id,scale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change whether the given text element on a layer should be scaled along the y axis or not.

`text_element_id` — The unique ID value of the text element to change

`yscale` — The yscale value (default is 1)

</details>

**Особенности применения**

- Это масштабирует текст элемента, основанный на входе в колесо мыши.
- Затем он получает идентификатор текстового элемента 1 из слоя Активы, и получает его x- и y.
- Поскольку этот код для Step события, вы должны инициализировать переменную _текст1_id в Create.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-8d6906350fa0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yscale.htm)

## layer_tilemap_create

`layer_tilemap_create(layer_id, x, y, tileset, width, height)` → `Id.TileMapElement`

**Статус** — Pure=`false`.

С этой функцией можно присвоить элемент плитки слою, который будет использоваться в качестве картона для картона в вашем проекте. Следует отметить, что вы не можете поместить плитку в отрицательное положение в картошке плитки, поэтому все плитки должны быть расположены в клетках от 0 до ширины - 1, 0 до высоты - 1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `x` | `Real` | Обязательный | Положение картошки в комнате |
| `y` | `Real` | Обязательный | Положение y картошки в комнате |
| `tileset` | `Asset.GMTileSet` | Обязательный | Используемый индекс набора плиток |
| `width` | `Real` | Обязательный | Карта ширины плитки (в клетках) |
| `height` | `Real` | Обязательный | Высота картофеля (в клетках) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a tile-set asset to a layer to be used as a tile map in your project. It is worth noting that you cannot place tiles at negative positions within the tile map, so all tiles must be placed within the cell spaces 0 to width - 1, 0 to height - 1.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`x` — The x position of the tile map in the room

`y` — The y position of the tile map in the room

`tileset` — The tile set index to be used

`width` — The width tile map (in cells)

`height` — The height of the tile map (in cells)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Нельзя поместить плитку в отрицательное положение в картонной карте, поэтому все плитки должны быть расположены внутри ячеек от 0 до ширины - 1, от 0 до высоты - 1.
- Вы предоставляете идентификатор слоя (который вы получаете, когда создаёте слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности) и затем первоначальную (x, y) позицию для добавления картофеля в комнату, набор плиток для использования, а затем ширину и высоту картошки в клетках (т.е. ширина 20 и высота 10) создадут картонную карту с 200 клетками в ширину и 10 клетками высотой), причем размер самих клеток определяется выбранным набором плиток.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-10a22544d3d3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_create.htm)

## layer_tilemap_destroy

`layer_tilemap_destroy(tilemap_element_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожит элемент картофеля. Обратите внимание, что это не удаляет слой, только картошку плитки из него, и если картонная карта была добавлена в редактор комнаты, то в следующий раз, когда вы покинете комнату и затем вернетесь, картошка будет воссоздана снова. Однако если комната является постоянной, то картонная карта будет удалена, если только она не будет вновь отключена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение картофеля, подлежащего уничтожению |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will destroy the given tile map element. Note that this does not remove the layer, only the tile map from it, and if the tile map is one that has been added in the room editor, then the next time you leave the room and then return, the tile map will be recreated again. However if the room is persistent, the tile map will be removed unless room persistence is switched off again.

`tilemap_element_id` — The unique ID value of the tile map to be destroyed

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это не удаляет слой, только картошку плитки. Если картонная карта была добавлена в Room Editor, то в следующий раз, когда вы покинете комнату и затем вернётесь, картонная карта будет создана снова.
- Вы представляете идентификатор картофеля (который вы получите, когда создаёте карту плитки с использованием layer_tilemap_create() или когда вы используете идентификатор слоя вместе с layer_get_tilemap_id()), и это удалит его.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-36d3dee8402b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_destroy.htm)

## layer_tilemap_exists

`layer_tilemap_exists(layer_id, tilemap_element_id)` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы проверить и проверить, существует ли элемент картофелины на любом данном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check and see if a tile map element exists on any given layer.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

`tilemap_element_id` — The unique ID value of the tile map element to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Данная функция работает в пределах текущей целевой комнаты - по умолчанию комната, в которой она называется, - которая может быть установлена с помощью функции layer_set_target_room().
- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности) и идентификационный элемент плиточной карты (что вы получаете, когда вы создаёте элемент картофелины с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает либо true, если элемент существует, либо false, если он не существует.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a560e9c93567) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_exists.htm)

## layer_tilemap_get_colmask

`layer_tilemap_get_colmask(tilemap_element_id)` → `Asset.GMSprite`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения спрайтного изображения, используемого в качестве маски обнаружения столкновения для этой картошки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Идентификатор элемента плиточной карты, для которого вы хотите знать колмаск. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the sprite that is being used as the collision mask for this tilemap.

`tilemap_element_id` — The Id of the tilemap element for which you wish to know the colmask of.

</details>

**Особенности применения**

- Маска обнаружения столкновения может быть установлена на layer_tilemap_set_colmask.
- Этот код получает идентификатор элемента картофеля на слое, а затем получает маску обнаружения столкновения снимок этой карточки с использованием layer_tilemap_get_colmask.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c63308523a08) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_colmask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_colmask.htm)

## layer_tilemap_get_id

`layer_tilemap_get_id(layer_id)` → `Id.TileMapElement`

**Статус** — Pure=`true`.

Функция служит для извлечения уникального идентификационного значения элемента картофеля на слое. Заметьте, что эта функция специально предназначена для использования с картами плитки, которые были добавлены в IDE, как если бы вы добавили картонную карту к слою с помощью кода, используя функцию layer_tilemap_create(), то она возвратит уникальный идентификатор элемента картичной карты, добавленного к ней. Если данный идентификатор плиточной карты неверен или картонная карта не существует, функция вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Уникальное идентификационное значение слоя для цели (или название слоя как струна) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID value of the tile map element on a layer. Note that this function is specifically designed for use with tile maps that have been added in the IDE, as if you add a tile map to a layer through code using the function layer_tilemap_create(), then it will return the unique ID for the tile map element added. If the given tilemap ID is incorrect or the tilemap doesn't exist, the function will return -1.

`layer_id` — The unique ID value of the layer to target (or the layer name as a string)

</details>

**Особенности применения**

- Вы подаете идентификатор слоя (который вы получаете, когда создаёте слой с использованием layer_create) или название слоя (как строки), и функция возвращает идентификатор, связанный с элементом плиточной карты на слое, если таковой имеется.
- Следует отметить, что эта функция специально предназначена для использования с картонными картами, добавленными в СИЗ.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c95df2d6ffa8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_id.htm)

## layer_tilemap_set_colmask

`layer_tilemap_set_colmask(tilemap_element_id, index)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки спрайтного изображения, используемого в качестве маски для обнаружения столкновения для этой картошки. Размеры спрайта должны соответствовать размерам скрите изображения, используемого для плитки. Если функция успевает, то она возвращается 0, если она не удаётся вернуть -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Идентификатор элемента плиточной карты, для которого вы хотите знать колмаск. |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта, который будет использоваться в качестве маски обнаружения столкновения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the sprite that is being used as the collision mask for this tilemap. The dimensions of the sprite must match the dimensions of the sprite being used for the tileset. If the function succeeds it will return 0, if it fails it will return -1

`tilemap_element_id` — The Id of the tilemap element for which you wish to know the colmask of.

`index` — The index of the sprite to be used as the collision mask

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b5cbfdf0da48) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_set_colmask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_set_colmask.htm)

## layer_vspeed

`layer_vspeed(layer_id, vspd)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для установления вертикальной скорости (в пикселях на рамку игры) слоя в пределах текущей комнаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для определения вертикальной скорости |
| `vspd` | `Real` | Обязательный | Вертикальная скорость (в пикселях на рамку игры) для установки |

Подсказка имён компилятора — `layer_vspeed(layer_id,speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to set the vertical speed (in pixels per game frame) of the layer within the currently scoped room.

`layer_id` — The unique ID value of the layer to set the vertical speed of

`vspd` — The vertical speed (in pixels per game frame) to set

</details>

**Особенности применения**

- Эта функция не влияет на какие-либо примеры объекта, уже содержащиеся или позднее добавленные в слое - они остаются в их положении (x, y), если только эти снимки объекта не контролируются последовательностью (т.е. когда in_sequence равен true).
- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create) или название слоя (как струна - это будет иметь эффект эффективности) и значение скорости для установки, где положительное значение вниз и отрицательное значение вверх.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6c7f5b2fb801) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_vspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_vspeed.htm)

## layer_x

`layer_x(layer_id, x)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы установить положение x слоя в пределах текущей комнаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для определения положения x |
| `x` | `Real` | Обязательный | Положение x в комнате для установки слоя в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to set the x position of the layer within the currently scoped room.

`layer_id` — The unique ID value of the layer to set the x position of

`x` — The x position in the room to set the layer to

</details>

**Особенности применения**

- Эта функция не влияет на какие-либо примеры объекта, уже содержащиеся или позднее добавленные в слое - они остаются в их положении (x, y), если только эти снимки объекта не контролируются последовательностью (т.е. когда in_sequence равен true).
- Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create) или название слоя (как струна - это будет иметь удар эффективности), и функция двигает слой заданное число пикселей вдоль горизонтальной оси комнаты.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-de2ded24425a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_x.htm)

## layer_y

`layer_y(layer_id, y)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы установить положение y слоя в пределах текущей комнаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Единственное идентификационное значение слоя для определения положения y |
| `y` | `Real` | Обязательный | Положение y в комнате для установки слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to set the y position of the layer within the currently scoped room.

`layer_id` — The unique ID value of the layer to set the y position of

`y` — The y position in the room to set the layer to

</details>

**Особенности применения**

- Эта функция не влияет на какие-либо примеры объекта, уже содержащиеся или позднее добавленные в слое - они остаются в их положении (x, y), если только эти снимки объекта не контролируются последовательностью (т.е. когда in_sequence равен true).
- Вы подаете идентификатор слоя (который вы получаете, когда создаёте слой с использованием layer_create) или название слоя (как струна - это будет иметь удар эффективности), и функция двигает слой заданное число пикселей вдоль вертикальной оси комнаты.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2ebe66783414) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_y.htm)

## room_add

`room_add()` → `Asset.GMRoom`

**Статус** — Pure=`false`.

Эта функция создаст новую, пустую комнату и добавит ее в вашу игру, возвращая свой индекс для хранения в переменной для всех других кодов, которые касаются этой комнаты. Обратите внимание, что каждая комната постоянно добавляется в игру до тех пор, пока не будет закрыта исчерпаемая, т.е. комнаты, добавленные кодом, не могут быть удалены снова.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new, empty, room and add it to your game, returning its index to be stored in a variable for all further codes that deal with this room. Note that each room is permanently added to the game until the executable is closed, i.e.: rooms added through code cannot be deleted again.

</details>

**Особенности применения**

- Новые комнаты не являются частью обычной заказной комнаты, поэтому у них нет "предыдущей" или "дальней" комнаты (что означает, что функции room_next и room_previous не будут работать). Чтобы перепрыгнуть из дополнительной комнаты в другую, вы должны использовать индекс самой комнаты.
- Каждая комната, добавленная таким образом, постоянно добавляется в игру до тех пор, пока не будет закрыта возможность выполнения, т.е. комнаты, добавленные кодом, не могут быть удалены снова.
- Это создаст новую комнату и хранит ее в переменной глобальной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2737ff3f9c9c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_add.htm)

## room_assign

`room_assign(ind, source)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция копирует один номер в другой, удаляя все образцы объекта, плитки и т.д. из комнаты, которую копируют, и полностью заменяет их содержимым новой комнаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMRoom` | Обязательный | Указатель зала, в который следует копировать. |
| `source` | `Asset.GMRoom` | Обязательный | Указатель зала, который будет скопирован. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function copies one room to another, removing all instances, tiles, etc., from the room that is being copied to and replaces them completely with the new room's contents.

`ind` — The index of the room to be copied to.

`source` — The index of the room to be copied from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, назвав эту функцию на активе комнаты, созданном в Asset Browser, навсегда изменит содержимое комнаты, и даже звонок game_restart не вернет комнату в первоначальное состояние. Только завершение игры и ее открытие снова начнется с комнаты в ее первоначальном состоянии.
- Вы поставляете комнату для копирования (либо как определено в Asset Browser, либо как возвращено функцией room_add), а также указатель исходный номер.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9b3c46bfc153) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_assign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_assign.htm)

## room_duplicate

`room_duplicate(index)` → `Asset.GMRoom`

**Статус** — Pure=`false`.

Это будет дублировать данный зал и возвращать указатель дубликата для использования во всех дополнительных звонках, чтобы указать новый зал.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель оригинального зала, который будет дублирован. |

Подсказка имён компилятора — `room_duplicate(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will duplicate a given room and return the duplicate's index to be used in all further calls to reference the new room.

`index` — The index of the original room to be duplicated.

</details>

**Особенности применения**

- Новые комнаты не являются частью обычной заказной комнаты, поэтому у них нет "предыдущей" или "дальней" комнаты (что означает, что функции room_next и room_previous не будут работать). Чтобы перепрыгнуть из дополнительной комнаты в другую, вы должны использовать индекс самой комнаты.
- Это будет дублировать комнату rm_level и присвоит указатель комнаты этой новой комнаты переменной глобальной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-00a4ead8186d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_duplicate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_duplicate.htm)

## room_exists

`room_exists(index)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли комната, которую вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель комнаты, который нужно проверить. |

Подсказка имён компилятора — `room_exists(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check and see whether the room you specify exists or not.

`index` — The index of the room to check.

</details>

**Особенности применения**

- Он принимает индекс комнаты (номер плавающей точки), а не название комнаты (строка).
- Эта функция является наиболее полезной, когда вы создаёте комнаты динамическо используя функцию room_add, но вы также можете использовать только переменные room_first и room_last или функции room_next и room_previous для получения конкретного индекса комнаты, или предоставить переменную, которая хранит индекс любой другой комнаты в вашей игре.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-70fd94683e64) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_exists.htm)

## room_get_camera

`room_get_camera(rm, vind)` → `Id.Camera`

**Статус** — Pure=`true`.

С помощью функции можно получить уникальный идентификатор индекса камеры, присвоенный конкретному виду в комнате, кроме текущего.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `rm` | `Asset.GMRoom` | Обязательный | Индекс комнаты для получения камеры обзора |
| `vind` | `Real` | Обязательный | Индекс портала для получения камеры |

Подсказка имён компилятора — `room_get_camera(ind,vind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the unique index ID of the camera assigned to a specific view in a room other than the current one.

`rm` — The index of the room to get the view camera of

`vind` — The index of the viewport to get the camera of

</details>

**Особенности применения**

- Вы даете комнату для использования, обзорный порт (от 0 до 7), и функция возвращает индекс камеры.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6dbc37f96d72) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_camera.htm)

## room_get_info

`room_get_info(index, [views], [instances], [layers], [layer_elements], [tilemap_data], [live])` → `Struct`

**Статус** — Pure=`true`.

Функция служит для получения всей информации в комнате. Она возвращает struct, которая содержит запрошенные данные, комната может быть очень большой, так что это может занять много времени, и факультативно некоторые данные могут быть опущены для ускорения. ПРИМЕЧАНИЕ: Tilemap данные представляют собой набор из всех индексов картошки, хранящихся в виде одного массива ширины * высоты, где x, у входа индексируется как (y*width)+x

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель комнаты. |
| `views` | `Bool` | Необязательный | Добавить информацию о виде комнаты к struct (задержка с true) |
| `instances` | `Bool` | Необязательный | Добавить информацию об объекте к struct (задержка с true) |
| `layers` | `Bool` | Необязательный | Добавить информацию о уровне комнаты к struct (запрещено к true) |
| `layer_elements` | `Bool` | Необязательный | Добавить информацию о элементе слоя к struct (по умолчанию к true), ПРИМЕЧАНИЕ: вы должны иметь слои, позволяющие получить любой layer_elements |
| `tilemap_data` | `Bool` | Необязательный | Добавить информацию о картонных картах в struct (по умолчанию до true), ПРИМЕЧАНИЕ: вы должны иметь слои и layer_elements, чтобы получить любой tilemap_data (если имеется) |
| `live` | `Bool` | Необязательный | Если вы запросите текущую комнату, то если это true (по умолчанию false), она сообщит данные в прямом эфире для текущей комнаты, иначе это данные WAD. |

Подсказка имён компилятора — `room_get_info(ind,[views],[instances],[layers],[layer_elements],[tilemap_data],[live])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get all the information on a room. It returns a struct that contains data that has been requested, a room can be very large so this can take a long time to complete, and optionally some data can be omitted to speed it up. NOTE: Tilemap data is an array of all the tilemap indices stored as a one dimensional array of width * height, where an x, y entry is indexed as (y*width)+x

`index` — The index of the room.

`views` — Add room view information to the struct (defaults to true)

`instances` — Add instance information to the struct (defaults to true)

`layers` — Add room layer information to the struct (defaults to true)

`layer_elements` — Add layer element information to the struct (defaults to true), NOTE: you must have layers enabled to get any layer_elements

`tilemap_data` — Add tilemap data information to the struct (defaults to true), NOTE: you must have layers and layer_elements enabled to get any tilemap_data (if present)

`live` — if you request the current room then if this is true (default is false) it will report the live data for the current room, otherwise it is the data from the WAD

</details>

**Особенности применения**

- Комната должна была быть создана ранее с помощью Asset Browser или добавлена в игру с использованием room_add.
- Формат возвращенного struct выглядит следующим образом:
- В массиве объектов хранится информация из хранилища (в том числе объект-образец, добавленный в комнату во время работы с использованием room_instance_add).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-16be234d4623) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_info.htm)

## room_get_name

`room_get_name(index)` → `String`

**Статус** — Pure=`true`.

Эта функция может использоваться для возвращения имени указанного помещения в качестве строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Индекс комнаты для проверки названия. |

Подсказка имён компилятора — `room_get_name(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to return the name of the specified room as a string.

`index` — The index of the room to check the name of.

</details>

**Особенности применения**

- Обратите внимание, что это всего лишь струна и не может использоваться для прямой ссылки на комнату, поскольку вам понадобится индекс комнаты.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2c4064aec17c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_name.htm)

## room_get_viewport

`room_get_viewport(rm, vind)` → `Array[Real]`

**Статус** — Pure=`true`.

С помощью функции можно получить подробности просмотрового портала в комнате, не относящейся к текущему.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `rm` | `Asset.GMRoom` | Обязательный | Индекс зала для получения данных о порту |
| `vind` | `Real` | Обязательный | Индекс порту для получения |

Подсказка имён компилятора — `room_get_viewport(ind,vind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the details of a viewport in a room other than the current one.

`rm` — The index of the room to get viewport data from

`vind` — The index of the viewport to get

</details>

**Особенности применения**

- Вы даете комнату и указатель порту для извлечения (от 0 до 7), и функция возвращает Аррей из 5 индексов, где:

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-4caa2177b434) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_viewport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_viewport.htm)

## room_goto

`room_goto(index)` → `Undefined`

**Статус** — Pure=`false`.

Запрашивает переход в заданную комнату. Смена комнаты происходит после завершения текущего события. Код ниже вызова ещё может выполниться.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Индекс комнаты, куда нужно идти. |

Подсказка имён компилятора — `room_goto(numb)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function permits you to go to any room in your game project, whether created using code or in the Asset Browser. This function will also trigger the Room End event.

`index` — The index of the room to go to.

</details>

**Особенности применения**

- Примечание Идентификационные номера комнаты не основаны на их заказе в Asset Browser или менеджере комнаты, и поэтому вам следует избегать прямого указания числа. Вместо этого используйте константу комнаты для актива, который вы хотите указать (который является просто его именем) или получить ее через функцию.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-9f8269458d42) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto.htm)

## room_goto_next

`room_goto_next()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно отправиться в следующую комнату, указанную в списке менеджера комнаты во время составления игры. Если эта комната не существует, будет допущена ошибка и игра будет вынуждена закрыться.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can make your game go to the next room as listed in the Room Manager at the time the game was compiled. If this room does not exist, an error will be thrown and the game will be forced to close.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-f1e95d8b121d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_next.htm)

## room_goto_previous

`room_goto_previous()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно отправить свою игру в прежнюю комнату, указанную в списке менеджера комнаты в момент составления игры. Если эта комната не существует, будет допущена ошибка и игра будет вынуждена закрыться. Эта функция также запустит Room End событие.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can make your game go to the previous room as listed in the Room Manager at the time the game was compiled. If this room does not exist, an error will be thrown and the game will be forced to close. This function will also trigger the Room End event.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-f107b3219ebe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_previous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_previous.htm)

## room_instance_add

`room_instance_add(index, x, y, obj)` → `Id.Instance`

**Статус** — Pure=`true`.

С помощью функции можно добавить объект в любую комнату, кроме текущей и в любом положении в этой комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель комнаты для добавления в него примера объекта. |
| `x` | `Real` | Обязательный | Положение х нового объекта. |
| `y` | `Real` | Обязательный | Положение y нового объекта. |
| `obj` | `Asset.GMObject` | Обязательный | Объект, чтобы добавить объектный пример. |

Подсказка имён компилятора — `room_instance_add(ind,x,y,obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can add an instance to any room other than the current one and at any position within that room.

`index` — The index of the room to add an object instance to.

`x` — The x position of the new instance.

`y` — The y position of the new instance.

`obj` — The object to add an instance of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, назвав эту функцию на активе комнаты, созданном в Asset Browser, навсегда добавит объект в комнату, и даже вызов game_restart не возвратит комнату в первоначальное состояние. Только завершение игры и ее открытие снова начнется с комнаты в ее первоначальном состоянии.
- Функция возвращает уникальный идентификатор объекта, который затем может быть использован в дальнейших функциях ссылки для установления свойств и т.д. этого объекта, но только после того, как игра входит в заданную комнату.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6fcc0b728ecf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_add.htm)

## room_instance_clear

`room_instance_clear(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит очистить комнату из всех образцов объекта (не требуется уничтожать события для объектов, которые удаляются). Заметьте, что вызов этой функции на элемент комнаты, созданный в Asset Browser, навсегда очистит комнату объектных образцов, и даже вызов game_restart() не возвратит комнату в первоначальное состояние (только окончание игры и ее открытие снова начнется с комнаты в ее первоначальном состоянии).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель зала, чтобы очистить все объектные примеры. |

Подсказка имён компилятора — `room_instance_clear(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will clear a room of all instances (no destroy events shall be called for the instances that are being removed). Note that calling this function on a room asset created in the Asset Browser will permanently clear the room of instances, and even calling game_restart() will not return the room to its original state (only ending the game and opening it again will start with the room in its original state again).

`index` — The index of the room to clear all instances in.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, назвав эту функцию на активе комнаты, созданном в Asset Browser, навсегда очистит комнату объект-образцов, и даже звонок game_restart не возвратит комнату в первоначальное состояние. Только окончание игры и ее открытие снова начнутся с комнаты в ее первоначальном состоянии.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-95a5026f0960) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_clear.htm)

## room_next

`room_next(numb)` → `Asset.GMRoom`

**Статус** — Pure=`false`.

С помощью функции можно получить указатель комнаты после ввода комнаты в функцию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `numb` | `Asset.GMRoom` | Обязательный | Индекс комнаты, чтобы получить следующий. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the index of the room after the room input into the function.

`numb` — The index of the room to get the next one after.

</details>

**Особенности применения**

- Эта функция не будет распознавать и учитывать комнаты, которые были добавлены динамическо с использованием room_add или room_duplicate.
- Например, вы можете воспользоваться комнатой переменной, чтобы получить текущую комнату, а затем использовать эту функцию, чтобы найти комнату, которая следует за ней, как указано в списке менеджера комнаты.
- Если нет места после того, что вы введите, то неверный идентификатор комнаты (-1) возвращается.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a10c88fc2871) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_next.htm)

## room_previous

`room_previous(numb)` → `Asset.GMRoom`

**Статус** — Pure=`false`.

С помощью функции можно получить указатель комнаты до ввода комнаты в функцию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `numb` | `Asset.GMRoom` | Обязательный | Индекс комнаты, чтобы получить его раньше. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the index of the room before the room input into the function.

`numb` — The index of the room to get the one before from.

</details>

**Особенности применения**

- Эта функция не будет распознавать и учитывать комнаты, которые были добавлены динамическо с использованием room_add или room_duplicate.
- Например, вы можете воспользоваться комнатой переменной, чтобы получить текущую комнату, а затем использовать эту функцию, чтобы найти комнату, которая находится перед ней, как указано в списке менеджера комнаты.
- Если нет места до того, как вы введите, то неверный идентификатор комнаты (-1) возвращается.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0761781b6758) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_previous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_previous.htm)

## room_restart

`room_restart()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет вновь включена в текущую комнату, как если бы она была только что внесена. Заметьте, что комната не будет возобновляться до конца события, где была названа функция, так что любой код после этого вызова будет по-прежнему работать, если в том же случае. Эта функция также запустит Room End событие.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will restart the current room, as if it had just been entered. Note that the room will not restart until the end of the event where the function was called, so any code after this has been called will still run if in the same event. This function will also trigger the Room End event.

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3bc22574da25) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_restart.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_restart.htm)

## room_set_camera

`room_set_camera(rm, vind, camera)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно отправить камеру в конкретный обзорный порт в комнате, кроме текущего.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `rm` | `Asset.GMRoom` | Обязательный | Указатель комнаты для установки камеры обзора |
| `vind` | `Real` | Обязательный | Указатель портала для установки камеры |
| `camera` | `Id.Camera` | Обязательный | Указатель камеры, который следует назначить |

Подсказка имён компилятора — `room_set_camera(ind,vind,camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can assign a camera to a specific viewport in a room other than the current one.

`rm` — The index of the room to set the view camera of

`vind` — The index of the viewport to assign the camera to

`camera` — The index of the camera to assign

</details>

**Особенности применения**

- Вы поставляете комнату, индекс обзора (от 0 до 7) и затем индекс камеры для использования.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-86bba02233dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_camera.htm)

## room_set_height

`room_set_height(index, h)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить (или установить) высоту любой комнаты в вашей игре, кроме текущей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Индекс комнаты для установки высоты. |
| `h` | `Real` | Обязательный | Новая высота комнаты в пикселях. |

Подсказка имён компилятора — `room_set_height(ind,h)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change (or set) the height of any room in your game except the current one.

`index` — The index of the room to set the height of.

`h` — The new height of the room in pixels.

</details>

**Особенности применения**

- Это создаст новый номер и хранит свой индекс в переменной глобальной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3ac65ed00ece) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_height.htm)

## room_set_persistent

`room_set_persistent(index, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить (или установить) стойкость любой комнаты в вашей игре, кроме текущей. Устойчивый номер будет поддерживать состояние всех объектов в этой комнате, если игрок уйдет и затем вернется, комната неустойчивая будет перенастраиваться в исходное состояние каждый раз.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Индекс зала для определения стойкости. |
| `val` | `Bool` | Обязательный | Должно ли помещение быть прочным (настоящим) или нет (ложным). |

Подсказка имён компилятора — `room_set_persistent(ind,pers)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change (or set) the persistence of any room in your game except the current one. A persistent room will maintain the state of all instances within that room if the player leaves and then returns, a non-persistent room will be reset to the initial state every time.

`index` — The index of the room to set the persistence of.

`val` — Whether the room shall be persistent (true) or not (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция не будет работать для того, чтобы выключить стойкость, если зал уже был посещен.
- Комната с стойкостью, обозначенная как true, будет поддерживать состояние всех объектов в этой комнате, если игрок уйдет и затем вернется, в то время как если стойкость будет помечена как false, она будет переустановляться в исходное состояние каждый раз.
- Это создаст новый номер и хранит свой индекс в переменной глобальной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7cb70b61df3d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_persistent.htm)

## room_set_view_enabled

`room_set_view_enabled(index, val)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно открыть (true) или отключить (false) вид на любую комнату в вашей игре, кроме текущей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель комнаты, которую нужно установить. |
| `val` | `Bool` | Обязательный | Позволяет ли (true) или отключает (false) обзор в данном помещении. |

Подсказка имён компилятора — `room_set_view_enabled(ind,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable (true) or disable (false) the view of any room within your game except the current one.

`index` — The index of the room to set.

`val` — Whether to enable (true) or disable (false) views in the given room.

</details>

**Особенности применения**

- Это позволит видеть комнату, индексированную в глобальном.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0b2e99528516) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_view_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_view_enabled.htm)

## room_set_viewport

`room_set_viewport(rm, vind, vis, xport, yport, wport, hport)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить свойства портала для любой комнаты в вашей игре, кроме текущей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `rm` | `Asset.GMRoom` | Обязательный | Указатель комнаты, которую следует установить |
| `vind` | `Real` | Обязательный | Индекс порту обзора для установки |
| `vis` | `Bool` | Обязательный | Видимость смотрового портала (true видна, false невидима) |
| `xport` | `Real` | Обязательный | Место для обзора в комнате |
| `yport` | `Real` | Обязательный | Положение y в порту обзора в комнате |
| `wport` | `Real` | Обязательный | Ширина (в пикселях) обзорного порта |
| `hport` | `Real` | Обязательный | Высота (в пикселях) обзорного портала |

Подсказка имён компилятора — `room_set_viewport(ind,vind,vis,xport,yport,wport,hport)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the viewport properties for any room in your game except the current one.

`rm` — The index of the room to set

`vind` — The index of the viewport to set

`vis` — The visibility of the viewport (true is visible, false is invisible)

`xport` — The x position for the viewport in the room

`yport` — The y position of the viewport in the room

`wport` — The width (in pixels) of the viewport

`hport` — The height (in pixels) of the viewport

</details>

**Особенности применения**

- Вы предоставляете комнату для установки смотрового портала в индексе просмотра (от 0 до 7) и затем, должен ли смотровой порт быть виден в начале комнаты или нет (назначается до true для обеспечения видимости порта, и false в остальном).
- Это позволит установить свойства обзорного портала в комнате, на которую сделаны ссылки в переменной глобальной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-511bd43ebeef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_viewport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_viewport.htm)

## room_set_width

`room_set_width(index, w)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить (или установить) ширину любой комнаты в вашей игре, кроме текущей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMRoom` | Обязательный | Указатель комнаты для определения ширины. |
| `w` | `Real` | Обязательный | Новая ширина комнаты в пикселях. |

Подсказка имён компилятора — `room_set_width(ind,w)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change (or set) the width of any room in your game except the current one.

`index` — The index of the room to set the width of.

`w` — The new width of the room in pixels.

</details>

**Особенности применения**

- Это создаст новый номер и хранит свой индекс в переменной глобальной.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-d3fe26f057a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_width.htm)

## tile_get_empty

`tile_get_empty(tiledata)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, является ли данный набор данных о плитках пустой плиткой или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check whether a given set of tile-data is for an empty tile or not.

`tiledata` — the tile-data to check

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), и функция возвращает true, если плитка пуста, или false, если есть индекс плитки.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-027bb288ee67) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_empty.htm)

## tile_get_flip

`tile_get_flip(tiledata)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, была ли в данном наборе данных из плитки перевернута плитка или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check whether in a given set of tile-data the tile has been flipped or not.

`tiledata` — the tile-data to check

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), и функция возвращает true, если плитка перевернута, или false, если нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-a9cc6df65b6e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_flip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_flip.htm)

## tile_get_index

`tile_get_index(tiledata)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения индекса плитки (положение плитки в виде плитки) на основе набора данных о плитке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the tile index (the position of the tile within the tile set image) from a set of tile-data.

`tiledata` — the tile-data to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При использовании этой функции обеспечивает достоверность данных о плитке, в противном случае обратное значение индекса не будет действительным, что может привести к неожиданному поведению.
- Вы указываете данные о плитках, которые могут быть извлечены с помощью функции tilemap_get(), и функция возвращает целое значение для индекса.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e2a879f0f631) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_index.htm)

## tile_get_mirror

`tile_get_mirror(tiledata)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, была ли в данном наборе данных по плитке зеркально сделана или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check whether in a given set of tile-data the tile has been mirrored or not.

`tiledata` — the tile-data to check

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), и функция возвращает true, если плитка зеркала, или false, если нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c19ca527ba21) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_mirror.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_mirror.htm)

## tile_get_rotate

`tile_get_rotate(tiledata)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, был ли в данном наборе данных по плитке поворачивается плитка на 90 градусов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check whether in a given set of tile-data the tile has been rotated 90 degrees or not.

`tiledata` — the tile-data to check

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), и функция возвращает true, если черепица поворачивается, или false, если нет.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-27a9016740ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_rotate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_rotate.htm)

## tile_set_empty

`tile_set_empty(tiledata)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки определенного набора данных о плитках в качестве пустой плитки. Эта функция возвращает модифицированный набор данных о плитках, который затем может применяться с использованием функции tilemap_set().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для установки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a given set of tile-data to be an empty tile. The function will return a modified tile-data set which can then be applied using the tilemap_set() function.

`tiledata` — the tile-data to set

</details>

**Особенности применения**

- Вы даете данные плитки, которые могут быть извлечены с помощью функции tilemap_get().

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-789804bf206c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_empty.htm)

## tile_set_flip

`tile_set_flip(tiledata, flip)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки определенного набора данных о плитках, чтобы перевернуть плитку или нет. Эта функция возвращает модифицированный набор данных о плитках, который затем может быть применен с помощью функции tilemap_set().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для установки |
| `flip` | `Bool` | Обязательный | Переключить на true и false, чтобы оставить его как есть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a given set of tile-data to flip the tile or not. The function will return a modified tile-data set which can then be applied using the tilemap_set() function.

`tiledata` — the tile-data to set

`flip` — Set to true to flip and false to leave it as-is

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), и затем ставите аргумент о переключении на true, если вы хотите, чтобы плитка была перевернута, или false, если вы хотите, чтобы плитка находилась в неподдельном состоянии.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-83b60c218a21) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_flip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_flip.htm)

## tile_set_index

`tile_set_index(tiledata, index)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления индекса плитки (положение плитки в виде плитки) для набора данных о плитке. Эта функция возвращает модифицированный набор данных о плитке, который затем может применяться с использованием функции tilemap_set().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для установки |
| `index` | `Real` | Обязательный | Целое индексное значение набора плиток, используемых для |

Подсказка имён компилятора — `tile_set_index(tiledata,tileindex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the tile index (the position of the tile within the tile set image) for a set of tile-data. The function will return a modified tile-data set which can then be applied using the tilemap_set() function.

`tiledata` — the tile-data to set

`index` — The integer index value of the tile set to use

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), а затем целое значение, которое отражает положение плитки (его индекс) в наборе плиток.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-de20e24bab02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_index.htm)

## tile_set_mirror

`tile_set_mirror(tiledata, mirror)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки определенного набора данных о плитках, чтобы зеркально отразить плитку или нет. Эта функция возвращает модифицированный набор данных о плитках, который затем может быть применен с использованием функции tilemap_set().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для установки |
| `mirror` | `Bool` | Обязательный | Настроить на true в зеркало и false, чтобы оставить его как есть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a given set of tile-data to mirror the tile or not. The function will return a modified tile-data set which can then be applied using the tilemap_set() function.

`tiledata` — the tile-data to set

`mirror` — Set to true to mirror and false to leave it as-is

</details>

**Особенности применения**

- Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), и затем ставите зеркальный аргумент либо в true, если вы хотите зеркальное зеркало, либо в false, если вы хотите, чтобы плитка находилась в по умолчанию, не зачарованном состоянии.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-ce08f993f54f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_mirror.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_mirror.htm)

## tile_set_rotate

`tile_set_rotate(tiledata, rotate)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки определенного набора данных о плитках, с тем чтобы повернуть плитку на 90 градусов или нет. Эта функция возвращает модифицированный набор данных о плитках, который затем может быть применен с использованием функции tilemap_set().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tiledata` | `Real` | Обязательный | данные для установки |
| `rotate` | `Bool` | Обязательный | Настроить на true, чтобы повернуть, и false, чтобы оставить как есть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a given set of tile-data to rotate the tile 90 degrees or not. The function will return a modified tile-data set which can then be applied using the tilemap_set() function.

`tiledata` — the tile-data to set

`rotate` — Set to true to rotate and false to leave it as-is

</details>

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7aaff48af1f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_rotate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_rotate.htm)

## tilemap_clear

`tilemap_clear(tilemap_element_id, tiledata)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете очистить/ установить всю плитку на данной картошке. По умолчанию значение 0 очищает всю плитку от слоя (главным образом делает все плитки «пустыми»), а вы можете использовать функцию специально выделенной плитки_* для создания ваших же плиточных данных для очистки картошки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для изменения |
| `tiledata` | `Constant.TileMask` | Обязательный | Данные о плитках, которые можно использовать для очистки слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can clear/set all the tiles on a given tile map. A default value of 0 will clear all the tiles from the layer (essentially making all tiles "empty"), while you can use the dedicated tile_* functions to create your own tile data to clear the tile map with.

`tilemap_element_id` — The unique ID value of the tile map element to change

`tiledata` — The tile data to use to clear the layer

</details>

**Особенности применения**

- Вы даете элемент картофеля (который вы получаете, когда вы создаете элемент картона с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и затем предоставляете телстой элемент, с которым вы хотите очистить слой.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-e84feb883538) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_clear.htm)

## tilemap_get

`tilemap_get(tilemap_element_id, x_cell, y_cell)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете извлечь данные о плитке из клетки элемента картофеля. Обратите внимание, что мы используем x/y клеточное положение, основанное на размерах сетки картофелины, а не как положение в комнате, так что "cell_x" - это значение от 0 до ширины картошки, а "cell_y" - это значение от 0 до высоты клеточной карты. Если вам нужны данные о плитке в определенном положении комнаты, то вам нужно использовать функцию tilemap_get_at_pixel().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для получения данных о плитке |
| `x_cell` | `Real` | Обязательный | Ячейка вдоль оси x для получения данных о плитке |
| `y_cell` | `Real` | Обязательный | Ячейка вдоль оси y для получения данных о плитке |

Подсказка имён компилятора — `tilemap_get(tilemap_element_id,cell_x,cell_y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the tile data from a cell of the tile map element. Note that we are using x/y cell positions based on the size of the tile map grid and not as a position in the room, so "cell_x" is a value from 0 to tile map width, and "cell_y" is a value from 0 to tile map height. If you need to get the data for a tile at a specific room position then you need to use the function tilemap_get_at_pixel().

`tilemap_element_id` — The unique ID value of the tile map element to get the tile-data of

`x_cell` — The cell along the x-axis to get the tile data from

`y_cell` — The cell along the y-axis to get the tile data from

</details>

**Особенности применения**

- ВО ВРЕМЯ, если плитка на картоне не изменилась (т.е. она не поворачивается, не переворачивается и т.д.), то обратное значение данных о плитке будет точно равно индексу плитки на плиточном наборе. Таким образом, вы можете создать "карты с коллиссией" плитки с использованием одной плитки на индексе 1 в комплекте плиток - например, - затем использовать эту функцию для проверки 1 или 0 (порожний плитовидный) для расчета столкновений.
- Вы даете ID элемента плитной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), а также место клетки x и y и функция возвращает данные о плитке "blob".

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-17a9d62a4cf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get.htm)

## tilemap_get_at_pixel

`tilemap_get_at_pixel(tilemap_element_id, x, y)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете извлечь данные о плитке из положения (в помещении) элемента картофеля. Если вам нужно получить данные о плитке из конкретной плиточной клетки, то вместо этого вы должны использовать функцию tilemap_get().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для получения данных о плитке |
| `x` | `Real` | Обязательный | Положение вдоль оси x для получения данных о плитке из (в комнатных пикселях) |
| `y` | `Real` | Обязательный | Положение вдоль оси y для получения данных о плитке из (в комнатных пикселях) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the tile data from a position (within the room) of the tile map element. If you need to get the tile data from a specific tile cell you should be using the function tilemap_get() instead.

`tilemap_element_id` — The unique ID value of the tile map element to get the tile-data of

`x` — The position along the x-axis to get the tile data from (in room pixels)

`y` — The position along the y-axis to get the tile data from (in room pixels)

</details>

**Особенности применения**

- ВО ВРЕМЯ, если плитка на картоне не изменилась (т.е. она не поворачивается, не переворачивается и т.д.), то обратное значение данных о плитке будет точно равно индексу плитки на плиточном наборе. Таким образом, вы можете создать "карты с коллиссией" плитки с использованием одной плитки на индексе 1 в комплекте плиток - например, - затем использовать эту функцию для проверки 1 или 0 (порожний плитовидный) для расчета столкновений.
- Вы даете идентификационный идентификатор элемента плитной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), а также положение x и y в комнате для получения данных о плитке, и функция возвращает теллярные данные "bleb".

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-00c76ddc43a0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_at_pixel.htm)

## tilemap_get_cell_x_at_pixel

`tilemap_get_cell_x_at_pixel(tilemap_element_id, x, y)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить ось x индивидуального карточного клетка, дав относительное положение x в комнате. Обратите внимание, что если значение находится вне зоны картофеля, и нет клетки, то оно вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля карты для определения положения клетки x |
| `x` | `Real` | Обязательный | Положение x в комнате, которое можно использовать для получения клетки |
| `y` | `Real` | Обязательный | Положение y в комнате, которое можно использовать для получения камеры |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the x-axis position of an individual tile map cell by giving the relative x-axis position within the room. Note that if the value is outside of the tile map area, and no cell is available, it will return -1.

`tilemap_element_id` — The unique ID value of the tile map element to get the cell x position of

`x` — The x position within the room to use for getting the cell

`y` — The y position within the room to use for getting the cell

</details>

**Особенности применения**

- Вы даете идентификационный идентификатор элемента плитной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), а также положение x и y внутри комнаты и функция возвращает x положение клетки в картонную карту для этой точки.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-513d6363bd87) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_x_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_x_at_pixel.htm)

## tilemap_get_cell_y_at_pixel

`tilemap_get_cell_y_at_pixel(tilemap_element_id, x, y)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить ось y индивидуального картофеля, дав относительное положение y в комнате. Обратите внимание, что если значение находится вне зоны plic картографирования и нет клетки, то оно вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Уникальное идентификационное значение элемента картофеля для определения положения клетки y |
| `x` | `Real` | Обязательный | Положение x в комнате, которое можно использовать для получения клетки |
| `y` | `Real` | Обязательный | Положение y в комнате, которое можно использовать для получения камеры |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the y-axis position of an individual tile map cell by giving the relative y-axis position within the room. Note that if the value is outside of the tile map area, and no cell is available, it will return -1.

`tilemap_element_id` — The unique ID value of the tile map element to get the cell y position of

`x` — The x position within the room to use for getting the cell

`y` — The y position within the room to use for getting the cell

</details>

**Особенности применения**

- Вы даете идентификационный идентификатор элемента плитной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), а также положение x и y внутри комнаты и функция возвращает положение y клетки в картотеке для этой точки.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-fee44d0f8fc1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_y_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_y_at_pixel.htm)

## tilemap_get_frame

`tilemap_get_frame(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Поскольку плитка может быть анимирована, иногда полезно знать, какая из кадра в настоящее время нарисуется и реагирует соответственно, так что с этой функцией вы можете получить текущий кадр индекс для данной картофелины.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля карты для получения рамного индекса |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Since tiles can be animated, it can sometimes be useful to know which frame is currently being drawn and react accordingly, so with this function you can retrieve the current frame index for a given tile map.

`tilemap_element_id` — The unique ID value of the tile map element to get the frame index of

</details>

**Особенности применения**

- Вы даете элемент картонной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает рамный индекс.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cd9fac5c12ac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_frame.htm)

## tilemap_get_global_mask

`tilemap_get_global_mask()` → `Real`

**Статус** — Pure=`true`.

Функция служит для извлечения маскировки бита для всех картонных карт, возвращая текущее значение маски или -1 в случае ошибки или 0, если маска не указана. Дополнительную информацию о глобальных масках битовой карты см. в функции tilemap_set_global_mask().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the bit mask value for all tile maps, returning the current mask value or -1 if there is an error or 0 if no mask is specified. For further information on global tile map bit masks, see the function tilemap_set_global_mask().

</details>

**Особенности применения**

- Функция возвращает текущее значение маски или -1, если есть ошибка.
- Дополнительную информацию о масках для битов глобальной картонной карты см. в функции tilemap_set_global_mask.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-84dab3068e0c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_global_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_global_mask.htm)

## tilemap_get_height

`tilemap_get_height(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить высоту (в клетках) элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для получения высоты |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the height (in cells) of the tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to get the height of

</details>

**Особенности применения**

- Вы даете элемент картонной карты (который вы получаете, когда создаёте элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает высоту (число клеток в ширину).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-6251eb2b8905) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_height.htm)

## tilemap_get_mask

`tilemap_get_mask(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения значения битной маски для данной картофелины. Дополнительную информацию о масках битовой карты см. в функции tilemap_set_mask().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для получения маски |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the bit mask value for the given tile map. For further information on tile map bit masks, see the function tilemap_set_mask().

`tilemap_element_id` — The unique ID value of the tile map element to get the mask of

</details>

**Особенности применения**

- Вы даете никель элемента картона (который вы получаете, когда создаёте элемент картона с использованием layer_tilemap_create или когда вы используете функцию layer_tilemap_get_id), и функция возвращает текущее значение маски или -1, если есть ошибка.
- Дополнительную информацию о масках битовой карточки см. в функции tilemap_set_mask.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-09e7fe4f7bf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_mask.htm)

## tilemap_get_tile_height

`tilemap_get_tile_height(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить высоту (в пикселях) каждой плиточной клетки элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для определения высоты плиточных клеток |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the height (in pixels) of each tile cell of the tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to get the tile cell height of

</details>

**Особенности применения**

- Вы даете идентификационный идентификатор элемента плитной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает высоту установочной клетки плитки.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-4489c9de234f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_height.htm)

## tilemap_get_tile_width

`tilemap_get_tile_width(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить ширину (в пикселях) каждой плиточной клетки элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для определения ширины плиточных клеток |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the width (in pixels) of each tile cell of the tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to get the tile cell width of

</details>

**Особенности применения**

- Вы даете идентификационный идентификатор элемента плитной карты (который вы получаете, когда создаёте элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает ширину плиточной клетки.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7b70e8498928) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_width.htm)

## tilemap_get_tileset

`tilemap_get_tileset(tilemap_element_id)` → `Asset.GMTileSet`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить индексную стоимость набора плиток, присвоенную данному элементу картона на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для получения набора плитки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the index value of the tile set asset assigned to a given tile map element on a layer.

`tilemap_element_id` — The unique ID value of the tile map element to get the tile set from

</details>

**Особенности применения**

- Вы даете ID элемента Tile Map (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает индекс актива Tile Set.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-7e8b4552fe5d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tileset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tileset.htm)

## tilemap_get_width

`tilemap_get_width(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить ширину (в клетках) элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для получения ширины |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the width (in cells) of the tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to get the width of

</details>

**Особенности применения**

- Вы даете элемент картонной карты (который вы получаете, когда создаёте элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает ширину (число клеток в ширину).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-c6387b52e2e0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_width.htm)

## tilemap_get_x

`tilemap_get_x(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить x положение (в комнате) элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для определения положения x |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the x position (within the room) of the tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to get the x position of

</details>

**Особенности применения**

- Вы даете элемент картонной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает положение оси x.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-48f05fd613d3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_x.htm)

## tilemap_get_y

`tilemap_get_y(tilemap_element_id)` → `Real`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить положение y (в комнате) элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Уникальное идентификационное значение элемента картофеля для определения положения y |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can retrieve the y position (within the room) of the tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to get the y position of

</details>

**Особенности применения**

- Вы даете элемент картофеля карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и функция возвращает положение оси y.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-b4aa16837d2e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_y.htm)

## tilemap_set

`tilemap_set(tilemap_element_id, tiledata, xcell, ycell)` → `Bool`

**Статус** — Pure=`false`.

Функция служит для установки любой клетки (в квадрате сетки) в элементе картофелины на слое на новую плитку. Функция будет возвращена true, если плитка была успешно установлена, и false, если была проблема и она не была установлена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для изменения |
| `tiledata` | `Constant.TileMask` | Обязательный | Данные о плитках, которые необходимо установить |
| `xcell` | `Real` | Обязательный | Положение ячейки (grid) вдоль оси x |
| `ycell` | `Real` | Обязательный | Положение ячейки (grid) вдоль оси y |

Подсказка имён компилятора — `tilemap_set(tilemap_element_id,tiledata,cell_x,cell_y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set any cell (grid square) within the tile map element on the layer to a new tile. The function will return true if the tile was successfully set and false if there was an issue and it wasn't set.

`tilemap_element_id` — The unique ID value of the tile map element to change

`tiledata` — The tile data to set

`xcell` — The cell (grid) position to set along the x-axis

`ycell` — The cell (grid) position to set along the y-axis

</details>

**Особенности применения**

- Вы можете получить данные о плитке с помощью функции tilemap_get() и затем использовать функции плитки_ для изменения ее перед настройкой клетки с использованием этой функции.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-0efd9adf4124) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set.htm)

## tilemap_set_at_pixel

`tilemap_set_at_pixel(tilemap_element_id, tiledata, xcell, ycell)` → `Bool`

**Статус** — Pure=`false`.

Функция служит для установки клетки в элементе картофелины на слое на новую плитку с использованием фактического положения плитки для изменения внутри комнаты. Функция будет возвращена true, если плитка была успешно установлена, и false, если была проблема и она не была установлена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для изменения |
| `tiledata` | `Constant.TileMask` | Обязательный | Данные о плитках для установки |
| `xcell` | `Real` | Обязательный | Положение x (в комнате) |
| `ycell` | `Real` | Обязательный | Положение y (в комнате) |

Подсказка имён компилятора — `tilemap_set_at_pixel(tilemap_element_id,tiledata,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a cell within the tile map element on the layer to a new tile using the actual position of the tile to change within the room. The function will return true if the tile was successfully set and false if there was an issue and it wasn't set.

`tilemap_element_id` — The unique ID value of the tile map element to change

`tiledata` — The tile set data to set

`xcell` — The x position (in the room)

`ycell` — The y position (in the room)

</details>

**Особенности применения**

- Вы можете получить данные о плитках с помощью функции tilemap_get_at_pixel() и затем использовать функции плитки_, чтобы изменить их, прежде чем вновь установить их с помощью этой функции.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-014aa4416089) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_at_pixel.htm)

## tilemap_set_global_mask

`tilemap_set_global_mask(mask)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки маски плиток бита для всех картонных карт в игре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `mask` | `Constant.TileMask` | Обязательный | Значение маски |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the tile bit mask for all tile maps in the game.

`mask` — The mask value to use

</details>

**Особенности применения**

- ВАЖНИЙ, вы должны всегда иметь по крайней мере одни и те же биты, установленные в глобальной маске, чтобы сделать маски на картонные карты (tilmaps_set_mask) работать так, как вы ожидали. Например, глобальная маска 0b00001111111101 будет заставлять бит от 1 до 0 в любой карточной маске из-за "и" рыскания двух масок, независимо от того, установлена ли эта часть там или нет.
- Идея в том, что если у вас есть, например, довольно маленькие плитки размером 16 х 16 плиток, то в каждом наборе плиток будет в общей сложности 256 различных плиток, которые используют только 8 бит вашего индекса в (из имеющихся 19 битов данных).
- Маскировка битной карты — это продвинутая особенность, позволяющая использовать биты из плиточных данных "bleb" для собственного использования.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-20d763eb46e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_global_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_global_mask.htm)

## tilemap_set_height

`tilemap_set_height(tilemap_element_id, height)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения размера элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для определения высоты |
| `height` | `Real` | Обязательный | Значение высоты (в "клетках") |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to resize a tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to set the height of

`height` — The height value (in "cells")

</details>

**Особенности применения**

- Вы даете идентификационный номер элемента плитной карты (который вы получаете, когда создаёте элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и новую высоту карты плитки в плиточных клетках.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-cb0f0b9db8e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_height.htm)

## tilemap_set_mask

`tilemap_set_mask(tilemap_element_id, mask)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки маски плиток бита для одной картошки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для установки маски |
| `mask` | `Constant.TileMask` | Обязательный | Значение маски |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the tile bit mask for a single tile map.

`tilemap_element_id` — The unique ID value of the tile map element to set the mask of

`mask` — The mask value

</details>

**Особенности применения**

- Вы даете идентификационный номер элемента картонной карты (который вы получаете, когда создаёте элемент карточной карты с использованием layer_tilemap_create или когда вы используете функцию layer_tilemap_get_id), и затем значение маски.
- Маскировка битной карты — это продвинутая особенность, позволяющая использовать биты из плиточных данных "bleb" для собственного использования.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-3db371a75d0f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_mask.htm)

## tilemap_set_width

`tilemap_set_width(tilemap_element_id, width)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения размера элемента картофеля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для определения ширины |
| `width` | `Real` | Обязательный | Значение ширины (в "клетках") |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to resize a tile map element.

`tilemap_element_id` — The unique ID value of the tile map element to set the width of

`width` — The width value (in "cells")

</details>

**Особенности применения**

- Вы даете идентификационный номер элемента плитной карты (который вы получаете, когда создаёте элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и новую ширину карты плитки в плиточных клетках.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-20a9a81faf43) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_width.htm)

## tilemap_tileset

`tilemap_tileset(tilemap_element_id, tileset_index)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете изменить набор плиток, присвоенный данному элементу картона на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для изменения |
| `tileset_index` | `Asset.GMTileSet` | Обязательный | Новый индекс набора плиток, который будет использоваться |

Подсказка имён компилятора — `tilemap_tileset(tilemap_element_id,tileset)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can change the tile set asset assigned to a given tile map element on a layer.

`tilemap_element_id` — The unique ID value of the tile map element to change

`tileset_index` — The new tile set index to use

</details>

**Особенности применения**

- Вы даете идентификационный идентификатор элемента плитной карты (который вы получаете, когда вы создаете элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и затем предоставляете индекс плитки, и картонная карта получит новый спрайт.

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-1e21a883fe63) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_tileset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_tileset.htm)

## tilemap_x

`tilemap_x(tilemap_element_id, x)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует положение вдоль оси x помещения элемента картофеля актива на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для изменения |
| `x` | `Real` | Обязательный | Положение x картофеля |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the position along the x-axis of the room of the asset tile map element on the layer.

`tilemap_element_id` — The unique ID value of the tile map element to change

`x` — The x position for the tile map

</details>

**Особенности применения**

- Вы даете элемент картофеля (который вы получаете, когда вы создаете элемент картона с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), а затем устанавливаете значение x для использования (на основе координат комнаты).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-2f0251fea5b6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_x.htm)

## tilemap_y

`tilemap_y(tilemap_element_id, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует положение вдоль оси y помещения элемента картофеля актива на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Единственное идентификационное значение элемента картофеля для изменения |
| `y` | `Real` | Обязательный | Положение y для картофеля |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls the position along the y-axis of the room of the asset tile map element on the layer.

`tilemap_element_id` — The unique ID value of the tile map element to change

`y` — The y position for the tile map

</details>

**Особенности применения**

- Вы даете элемент картофеля (который вы получаете, когда вы создаете элемент картона с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), а затем устанавливаете значение y для использования (на основе координат комнаты).

[Карточка темы](../Темы/Asset_Management-Rooms.md#p-acdf839c4f41) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_y.htm)
