# Web And HTML5

[Алфавитный указатель](../Функции.md)

## analytics_event

`analytics_event(string)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция будет направлена конкретно указанному тексту поставщику анализа, который вы создали через параметры игры HTML5. Функция служит для создания индивидуального анализа для отслеживания чего-то вне сферы применения провайдера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, которую нужно отправить поставщику |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send the specified text to the analytics provider that you have set up through the HTML5 Game Options. This function can be used to create a custom analytic to track something outside of the scope of the provider being used.

`string` — A string to send to the provider

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-2614923830df) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event.htm)

## analytics_event_ext

`analytics_event_ext(string, string_param[0 -9], value[0 - 9], [...])` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция отправит указанный текст поставщику анализа, который вы установили через параметры HTML5. Функция служит для создания индивидуального анализа для отслеживания чего-то, не относящегося к сфере использования провайдера, и будет также принимать индивидуальные параметры/пары значений, где параметр является струной и значение плавающего числа. Для Google Analytics, вы можете добавить только одну дополнительную пару, в то время как Flurry будет принимать до 7.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, которую надо послать поставщику. |
| `string_param[0 -9]` | `Any` | Обязательный | Параметры для отправки. |
| `value[0 - 9]` | `Any` | Обязательный | Значение параметра (номер плавающей точки). |
| `...` | `Any` | Повторяемый | Дополнительные аргументы переменной длины. |

Подсказка имён компилятора — `analytics_event_ext(string, string_param_name1, number_value1, ...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send the specified text to the analytics provider that you have set up through the HTML5 Game Options. This function can be used to create a custom analytic to track something outside of the scope of the provider being used, and will also accept custom parameter/value pairs, where the parameter is a string and the value a real number. For Google Analytics, you can only add in one extra pair while Flurry will accept up to 7.

`string` — A string to send to the provider.

`string_param[0 -9]` — The parameter to send.

`value[0 - 9]` — The value of the parameter (a real number).

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-19c81c992335) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event_ext.htm)

## browser_input_capture

`browser_input_capture(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить, должно ли окно браузера улавливать все вводимые данные (настроить его на false) или же игра должна улавливать вход (настроить его на true). Заметьте, что эта функция предназначена только для модуля HTML5.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить ввод в игру |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set whether the browser window should capture all input (set it to false) or whether the game should capture the input (set it to true). Note that this function is for use with the HTML5 module only.

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-08219880e589) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_input_capture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_input_capture.htm)

## clickable_add

`clickable_add(x, y, tpe, url, target, params)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно создать обычай, щёлкнуть, пиктограмму, которая действует как "butt" вне игрового холста, но в самом окне браузера. Эта функция очень полезна для предотвращения создания браузера всплывающего окна при нажатии на кнопку, как это делается через сам GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x в окне. |
| `y` | `Real` | Обязательный | У положение в окне. |
| `tpe` | `Real` | Обязательный | Текстурная страница для изображения спрайта. |
| `url` | `String` | Обязательный | URL (адрес веб-сайта) для ссылки на или на сценарий, который будет запущен. |
| `target` | `String` | Обязательный | Это целевая область, чтобы открыть URL. |
| `params` | `Any` | Обязательный | Различные параметры для иконы. |

Подсказка имён компилятора — `clickable_add(x,y,spritetpe,URL,target,params)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a custom, clickable, icon that acts as a "button" outside of the game canvas, but within the browser window itself. This function is very useful to prevent the browser creating a pop-up window when clicking on the button as it is all done through GameMaker itself.

`x` — The x position within the window.

`y` — The y position within the window.

`tpe` — The texture page entry for the sprite to be used.

`url` — The URL (website address) to link to, or the script to be run.

`target` — This is the target area to open the URL in.

`params` — The various parameters for the icon.

</details>

**Особенности применения**

- Сначала вы должны установить положение, которое относительно (0,0) окна браузера (верхний левый угол), а затем предоставить текстурную страницу для рисунка спрайта, который вы хотите иметь для значки кнопки (см.: sprite_get_tpe()).
- Также стоит отметить, что если аргумент URL, в который вы проходите, это название функции сценария (ie: он не начинается с "http://") и сценарий называется gmallback_*, то вы можете получить прямую ленту в html5 события.

[Карточка темы](../Темы/Web_And_HTML5.md#p-a60019b9f1aa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add.htm)

## clickable_add_ext

`clickable_add_ext(x, y, tpe, url, target, params, alpha, scale)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно создать обычай, щёлкнуть, пиктограмму, которая действует как "butt" вне игрового холста, но в самом окне браузера. Эта функция очень полезна для предотвращения создания браузера всплывающего окна при нажатии на кнопку, как это делается через сам GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x в окне. |
| `y` | `Real` | Обязательный | У положение в окне. |
| `tpe` | `Real` | Обязательный | Текстурная страница для изображения спрайта. |
| `url` | `String` | Обязательный | URL (адрес веб-сайта) для ссылки на или на сценарий, который будет запущен. |
| `target` | `String` | Обязательный | Это целевая область, чтобы открыть URL. |
| `params` | `Any` | Обязательный | Различные параметры для иконы. |
| `alpha` | `Real` | Обязательный | Фото альфа-образец значки (по умолчанию 1). |
| `scale` | `Real` | Обязательный | Масштаб значка (по умолчанию 1). |

Подсказка имён компилятора — `clickable_add_ext(x,y,spritetpe,URL,target,params,scale,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a custom, clickable, icon that acts as a "button" outside of the game canvas, but within the browser window itself. This function is very useful to prevent the browser creating a pop-up window when clicking on the button as it is all done through GameMaker itself.

`x` — The x position within the window.

`y` — The y position within the window.

`tpe` — The texture page entry for the sprite to be used.

`url` — The URL (website address) to link to, or the script to be run.

`target` — This is the target area to open the URL in.

`params` — The various parameters for the icon.

`alpha` — The image alpha of the icon (default 1).

`scale` — The scale of the icon (default 1).

</details>

**Особенности применения**

- Эта функция работает точно так же, как и функция clickable_add(), где вы должны установить положение относительно (0,0) окна браузера, предоставить текстурную страницу для рисунка спрайта, который вы хотите иметь в кнопке (см.: sprite_get_tpe()), указать либо URL для открытия, либо сценарий (от Asset Browser из GameMaker), который будет открыт или запущен, затем установить цель и параметры для использования.
- Также стоит отметить, что если аргумент URL, в который вы проходите, это название функции сценария (ie: он не начинается с "http://") и сценарий называется gmallback_*, то вы можете получить прямую ленту в html5 события.

[Карточка темы](../Темы/Web_And_HTML5.md#p-8b625ccf2d28) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add_ext.htm)

## clickable_change

`clickable_change(index, tpe, x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить изображение спрайта и положение кликаемого значка, ранее созданного на clickable_add(). Обратите внимание, что это положение основано на окне, а не на холсте (0, 0) и что изображение спрайта должно быть указано непосредственно со страницы текстуры (см.: sprite_get_tpe()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Указатель кликаемого значка для изменения. |
| `tpe` | `Real` | Обязательный | Текстурная страница для изображения спрайта. |
| `x` | `Real` | Обязательный | Новое положение x в окне. |
| `y` | `Real` | Обязательный | Новое положение y в окне. |

Подсказка имён компилятора — `clickable_change(buttonid,spritetpe,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the sprite and position of a clickable icon previously created with clickable_add(). Please note that the position is based on the window, not the canvas, (0, 0) position and that the sprite must be referenced directly from the texture page (see: sprite_get_tpe()).

`index` — The index of the clickable icon to change.

`tpe` — The texture page entry for the sprite to be used.

`x` — The new x position within the window.

`y` — The new y position within the window.

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-5799e2430a88) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change.htm)

## clickable_change_ext

`clickable_change_ext(index, tpe, x, y, scale, alpha)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить изображение спрайта и положение кликаемого значка, ранее созданного на clickable_add(). Помните, что положение основано на окне, а не на холсте (0, 0) и что изображение спрайта должно быть указано непосредственно со страницы текстуры (см.: sprite_get_tpe()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Указатель кликаемого значка для изменения. |
| `tpe` | `Real` | Обязательный | Записи страницы текстуры для изображения спрайта, который будет использоваться |
| `x` | `Real` | Обязательный | Новое положение x в окне. |
| `y` | `Real` | Обязательный | Новое положение y в окне. |
| `scale` | `Real` | Обязательный | Масштаб значка (по умолчанию 1). |
| `alpha` | `Real` | Обязательный | Фото альфа-образец значки (по умолчанию 1). |

Подсказка имён компилятора — `clickable_change_ext(buttonid,spritetpe,x,y,scale,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the sprite and position of a clickable icon previously created with clickable_add(). Bear in mind that the position is based on the window, not the canvas, (0, 0) position and that the sprite must be referenced directly from the texture page (see: sprite_get_tpe()).

`index` — The index of the clickable icon to change.

`tpe` — The texture page entry for the sprite to be used

`x` — The new x position within the window.

`y` — The new y position within the window.

`scale` — The scale of the icon (default 1).

`alpha` — The image alpha of the icon (default 1).

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-5e08163c6c0e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change_ext.htm)

## clickable_delete

`clickable_delete(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция должна использоваться для удаления кликаемого пиктограммы, ранее созданной с clickable_add() из окна игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Указатель кликаемого значка для удаления. |

Подсказка имён компилятора — `clickable_delete(buttonid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function must be used to remove a clickable icon previously created with clickable_add() from the game window.

`index` — Index of the clickable icon to remove.

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-f3702a506043) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_delete.htm)

## clickable_exists

`clickable_exists(index)` → `Bool`

**Статус** — Pure=`true`.

Данная функция возвращает, создан ли значок DOM с указанным индексом, или нет. Обратите внимание, что значение, используемое для проверки, должно быть инициализировано ранее, иначе вы получите ошибку, которая приведет к закрытию GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Указатель клика, подходящий для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a clickable DOM icon has been created with the specified index exists or not. Please note, that the value used for checking must have been initialised previously or else you will get an error causing GameMaker to close.

`index` — The index of the clickable to check.

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-0570c7d8dde5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_exists.htm)

## clickable_set_style

`clickable_set_style(index, map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет установить свойства стиля CSS для данной кнопки через пары ключей/значений в представленной DS Карте.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Индекс кликаемого значка в стиль. |
| `map` | `Undefined` | Обязательный | Индекс карты DS для определения стиля. |

Подсказка имён компилятора — `clickable_set_style(buttonid,map)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function lets you set the CSS style properties for the given button via the key/value pairs in the provided DS Map.

`index` — The index of the clickable icon to style.

`map` — The index of the DS Map to set the style from.

</details>

[Карточка темы](../Темы/Web_And_HTML5.md#p-c267e83ed9ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_set_style.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_set_style.htm)

## url_get_domain

`url_get_domain()` → `String`

**Статус** — Pure=`true`.

Вы можете использовать это для получения домена, где играет ваша игра HTML5.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this to get the domain where your HTML5 game is being played.

</details>

**Особенности применения**

- Это сохранит домен вашей игры в переменной "dom_name".

[Карточка темы](../Темы/Web_And_HTML5.md#p-23d5d2eabf94) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_get_domain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_get_domain.htm)

## url_open

`url_open(url)` → `Undefined`

**Статус** — Pure=`false`.

Это откроет указанный URL на браузере выбранного устройства для целей или, если вы используете модуль HTML5, в открытом браузере.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Ссылка на URL (адрес веб-сайта). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will open the specified URL on the browser of the chosen target device, or, if you are using the HTML5 module, in the currently open browser.

`url` — The URL (website address) to link to.

</details>

**Особенности применения**

- Это откроет страницу GameMaker в текущем окне.

[Карточка темы](../Темы/Web_And_HTML5.md#p-7643cfdf3da0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open.htm)

## url_open_ext

`url_open_ext(url, target)` → `Undefined`

**Статус** — Pure=`false`.

Это откроет указанный URL на браузере выбранного устройства для целей или, если вы используете модуль HTML5, в открытом браузере.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Ссылка на URL (адрес веб-сайта). |
| `target` | `String` | Обязательный | Это целевая область, чтобы открыть URL. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will open the specified URL on the browser of the chosen target device, or, if you are using the HTML5 module, in the currently open browser.

`url` — The URL (website address) to link to.

`target` — This is the target area to open the URL in.

</details>

**Особенности применения**

- Определённый вами параметр "Целенаправления" является таким же, как и стандартное значение JavaScript "имя", когда вы используете метод open(), и вы должны знать, что все, кроме "_сам" могут привести к блокированию браузера, или спросить пользователя, хотят ли они его разрешить.
- Это откроет страницу GameMaker в новом окне.

[Карточка темы](../Темы/Web_And_HTML5.md#p-3e182b16a158) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_ext.htm)

## url_open_full

`url_open_full(url, target, options)` → `Undefined`

**Статус** — Pure=`false`.

Это откроет указанный URL на браузере выбранного устройства для целей или, если вы используете модуль HTML5, в открытом браузере.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `String` | Обязательный | Ссылка на URL (адрес веб-сайта). |
| `target` | `String` | Обязательный | Это целевая область, чтобы открыть URL. |
| `options` | `String` | Обязательный | Стандартные параметры браузера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will open the specified URL on the browser of the chosen target device, or, if you are using the HTML5 module, in the currently open browser.

`url` — The URL (website address) to link to.

`target` — This is the target area to open the URL in.

`options` — Standard browser options.

</details>

**Особенности применения**

- Определённый вами параметр "Целенаправления" является таким же, как стандартное значение JavaScript "имя", когда вы используете метод open() (учитывайте, что все, кроме "_сам" могут привести к блокированию браузера или спрашивайте пользователя, хотят ли они разрешить это), и "варианты" - это то же самое, что параметр JavaScript "specs" для контроля за свойствами, которые должно отображать новое окно/таб (не все браузеры могут поддерживать все функции).
- Это открыло бы страницу GameMaker в новом окне, которое не может быть увеличено, имеет высоту 200 пикселей и никаких свитков при работе в HTML5 или в новом окне в браузере выбранного устройства.

[Карточка темы](../Темы/Web_And_HTML5.md#p-503dcb7b76ed) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_full.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_full.htm)
