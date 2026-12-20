# Записи 2113001–2114000

[По модулям](README.md) · [Предыдущий том](symbols-2113.md) · [Следующий том](symbols-2115.md)

<a id="sym-2113001"></a>

## on_hover_combo_box

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2155 · function

```
on_hover_combo_box(self, edited_category: str)
```

AST · строки 2155–2158

```
2156 Записывает в selection значение self._parent.selected_categories()
2158 Записывает в self._selected_categories значение selection if edited_category in selection else [edited_category]
```

<a id="sym-2113002"></a>

## on_current_index_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2160 · function

```
on_current_index_changed(self, combo_index, editor)
```

AST · строки 2160–2161

```
2161 Вызывает self._parent.update_category_verbosities(self._selected_categories, editor.itemText(combo_index))
```

<a id="sym-2113003"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2170 · function

```
__init__( self, logging_model: LoggingModel, parent: Optional[QtWidgets.QWidget] = None)
```

AST · строки 2170–2195

```
2174 Вызывает super().__init__(parent=parent)
2176 Вызывает self.setModel(logging_model)
2177 Вызывает self.header().setSectionResizeMode( LoggingModel.CATEGORY_COLUMN, QtWidgets.QHeaderView.Stretch)
2180 Вызывает self.resizeColumnToContents(LoggingModel.VERBOSITY_COLUMN)
2181 Вызывает self.header().setSectionResizeMode( LoggingModel.VERBOSITY_COLUMN, QtWidgets.QHeaderView.Fixed)
2184 Вызывает self.header().setStretchLastSection(False)
2186 Вызывает self.setItemDelegateForColumn( LoggingModel.VERBOSITY_COLUMN, LoggingVerbosityItemDelegate(logging_model.verbosity_levels, self))
2190 Вызывает self._open_persistent_editors()
2191 Вызывает logging_model.modelAboutToBeReset.connect(self._pre_change_model)
2192 Вызывает logging_model.modelReset.connect(self._post_change_model)
2194 Вызывает self.setSelectionBehavior(QtWidgets.QTreeView.SelectRows)
2195 Вызывает self.setSelectionMode(QtWidgets.QTreeView.ExtendedSelection)
```

<a id="sym-2113004"></a>

## _pre_change_model

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2197 · function

```
_pre_change_model(self)
```

AST · строки 2197–2198

```
2198 Записывает в self.scroll_height значение self.verticalScrollBar().value()
```

<a id="sym-2113005"></a>

## _post_change_model

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2200 · function

```
_post_change_model(self)
```

AST · строки 2200–2202

```
2201 Вызывает self.verticalScrollBar().setSliderPosition(self.scroll_height)
2202 Вызывает self._open_persistent_editors()
```

<a id="sym-2113006"></a>

## _open_persistent_editors

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2204 · function

```
_open_persistent_editors(self)
```

AST · строки 2204–2207

```
2205 Цикл — for row in range(self.model().rowCount())
2206   Записывает в verbosity_level_index значение self.model().index(row, LoggingModel.VERBOSITY_COLUMN)
2207   Вызывает self.openPersistentEditor(verbosity_level_index)
```

<a id="sym-2113007"></a>

## selected_categories

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2209 · function

```
list[str] selected_categories(self)
```

AST · строки 2209–2219

```
2210 Записывает в model значение self.model()
2211 Записывает в selected_categories значение []
2212 Цикл — for selection_range in self.selectionModel().selection()
2213   Записывает в rows значение range(selection_range.top(), selection_range.bottom() + 1)
2214   Цикл — for row in rows
2215     Записывает в category_index значение model.index(row, 0)
2216     Записывает в category значение model.data(category_index, QtCore.Qt.DisplayRole)
2217     Вызывает selected_categories.append(category)
2219 Возвращает selected_categories
```

<a id="sym-2113008"></a>

## update_category_verbosities

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2221 · function

```
update_category_verbosities(self, categories: list[str], new_verbosity: str)
```

AST · строки 2221–2227

```
2222 Записывает в model значение self.model()
2223 Записывает в category_verbosities значение model.category_verbosities
2224 Цикл — for category in categories
2225   Записывает в category_verbosities[category] значение new_verbosity
2227 Записывает в model.category_verbosities значение category_verbosities
```

<a id="sym-2113009"></a>

## _filter_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2247 · function

```
collections.OrderedDict _filter_value( self, value: Optional[dict[str, Optional[str]]] )
```

AST · строки 2247–2277

```
2251 Операция — '''
    Filter function to modify the incoming value before updating or
    overriding the setting.

    This ensures that LoggingSetting values are always provided using
    a dictionary (regular Python dict or OrderedDict) or None. An exception
    is raised otherwise.

    The resulting dictionary will include a key/value pair for each
    category in the LoggingSetting. Category names not present in the
    input dictionary will have a value of None in the output dictionary.
    '''
2263 Если value is None
2264   Записывает в value значение collections.OrderedDict()
2265 Иначе
2266   Защищённый блок — try
2267     Записывает в value значение collections.OrderedDict(value)
2268     Обработчик исключения — except Exception as e
2269       Выбрасывает исключение — raise ValueError( 'Invalid LoggingSetting value. Values must be ' f'either dictionary-typed or None: {e}')
2273 Цикл — for category in self._categories
2274   Если category not in value
2275     Записывает в value[category] значение None
2277 Возвращает value
```

<a id="sym-2113010"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2279 · function

```
__init__( self, *args, categories: Optional[list[str]] = None, verbosity_levels: Optional[list[str]] = None, **kwargs )
```

AST · строки 2279–2303

```
2286 Операция — '''
    Create a new LoggingSetting object.

    Args:
        value           : dict[str, Optional[str]]
        categories      : The initial list of logging categories.
        verbosity_levels: The possible settings for verbosity level of
                          each category.
    '''
2298 Записывает в self._categories значение categories or []
2300 Вызывает super().__init__(*args, **kwargs)
2302 Записывает в self._verbosity_levels значение ( verbosity_levels or self.DEFAULT_VERBOSITY_LEVELS)
```

<a id="sym-2113011"></a>

## get_command_line_arg

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2305 · function

```
str get_command_line_arg( self, override_device_name: Optional[str] = None )
```

AST · строки 2305–2324

```
2308 Операция — '''
    Generate the command line argument for specifying the logging
    configuration based on the value currently stored in the Setting.

    Only categories that have a verbosity level specified are included in
    the result. If no categories have a verbosity level specified, an
    empty string is returned.
    '''
2316 Записывает в value значение self.get_value(override_device_name)
2318 Записывает в logging_strings значение [ f'{category} {level}' for category, level in value.items() if level]
2321 Если not logging_strings
2322   Возвращает ''
2324 Возвращает f'-LogCmds=\"{", ".join(logging_strings)}\"'
```

<a id="sym-2113012"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2326 · function

```
QtWidgets.QVBoxLayout _create_widgets( self, override_device_name: Optional[str] = None )
```

AST · строки 2326–2447

```
2329 Записывает в model значение LoggingModel( categories=self._categories, verbosity_levels=self._verbosity_levels)
2332 Записывает в model.category_verbosities значение self._value
2333 Записывает в view значение LoggingSettingVerbosityView(logging_model=model)
2334 Вызывает view.setMinimumHeight(150)
2336 Вызывает self.set_widget( widget=view, override_device_name=override_device_name)
2339 Записывает в edit_layout значение QtWidgets.QVBoxLayout()
2340 Вызывает edit_layout.addWidget(view)
2342 Записывает в add_category_button значение QtWidgets.QPushButton('Add Category')
2343 Вызывает add_category_button.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
2344 Вызывает edit_layout.addWidget(add_category_button)
2346 Вложенное определение — def on_add_category_button_clicked():
2362 Вызывает add_category_button.clicked.connect(on_add_category_button_clicked)
2364 Записывает в remove_category_button значение QtWidgets.QPushButton('Remove Category')
2365 Вызывает remove_category_button.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
2366 Вызывает edit_layout.addWidget(remove_category_button)
2368 Вложенное определение — def on_remove_category_button_clicked():
2391 Вызывает remove_category_button.clicked.connect( on_remove_category_button_clicked)
2396 Записывает в REMOVE_BUTTON_DISABLED_TOOLTIP значение ( 'Default categories for the device cannot be removed')
2398 Вызывает remove_category_button.setEnabled(False)
2399 Вызывает remove_category_button.setToolTip(REMOVE_BUTTON_DISABLED_TOOLTIP)
2403 Вложенное определение — def on_view_selectionChanged(selected, deselected):
2420 Вызывает view.selectionModel().selectionChanged.connect( on_view_selectionChanged)
2423 Вложенное определение — def on_logging_model_modified(override_device_name=None):
2429 Вызывает model.dataChanged.connect( lambda top_left_index, bottom_right_index, roles, override_device_name=override_device_name: on_logging_model_modified( override_device_name=override_device_name))
2435 Вызывает model.rowsInserted.connect( lambda parent, first, last, override_device_name=override_device_name: on_logging_model_modified( override_device_name=override_device_name))
2441 Вызывает model.rowsRemoved.connect( lambda parent, first, last, override_device_name=override_device_name: on_logging_model_modified( override_device_name=override_device_name))
2447 Возвращает edit_layout
```

<a id="sym-2113013"></a>

## _create_widgets::on_add_category_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2346 · function

```
_create_widgets::on_add_category_button_clicked()
```

AST · строки 2346–2360

```
2347 Записывает в category, ok значение QtWidgets.QInputDialog().getText( add_category_button, "Add Category", "Category name:", QtWidgets.QLineEdit.Normal)
2350 Если not ok
2351   Завершает вызов без значения
2353 Записывает в category значение category.strip()
2354 Если not category
2355   Завершает вызов без значения
2357 Если model.add_user_category(category)
2358   Записывает в verbosity_level_index значение model.index( model.rowCount() - 1, LoggingModel.VERBOSITY_COLUMN)
2360   Вызывает view.openPersistentEditor(verbosity_level_index)
```

<a id="sym-2113014"></a>

## _create_widgets::on_remove_category_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2368 · function

```
_create_widgets::on_remove_category_button_clicked()
```

AST · строки 2368–2389

```
2369 Записывает в category_indices значение view.selectionModel().selectedRows( LoggingModel.CATEGORY_COLUMN)
2371 Если not category_indices
2372   Завершает вызов без значения
2374 Записывает в category_list_str значение ''
2375 Записывает в category_list значение []
2376 Цикл — for category_index in category_indices
2377   Записывает в category значение model.itemFromIndex(category_index).text()
2378   Вызывает category_list.append(category)
2379   Обновляет category_list_str операцией += с f'{category}\n'
2380 Записывает в reply значение QtWidgets.QMessageBox.question( remove_category_button, 'Confirm Remove Category', ('Are you sure you would like to remove the following categories: ' f'{category_list_str}'), QtWidgets.QMessageBox.Yes, QtWidgets.QMessageBox.No)
2386 Если reply == QtWidgets.QMessageBox.Yes
2387   Вызывает view.selectionModel().clear()
2388   Цикл — for category in category_list
2389     Вызывает model.remove_user_category(category)
```

<a id="sym-2113015"></a>

## _create_widgets::on_view_selectionChanged

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2403 · function

```
_create_widgets::on_view_selectionChanged(selected, deselected)
```

AST · строки 2403–2418

```
2404 Вызывает remove_category_button.setEnabled(False)
2405 Вызывает remove_category_button.setToolTip(REMOVE_BUTTON_DISABLED_TOOLTIP)
2407 Записывает в category_indices значение view.selectionModel().selectedRows( LoggingModel.CATEGORY_COLUMN)
2409 Если not category_indices
2410   Завершает вызов без значения
2412 Записывает в all_user_category значение True
2413 Цикл — for category_index in category_indices
2414   Записывает в category значение model.itemFromIndex(category_index).text()
2415   Обновляет all_user_category операцией &= с model.is_user_category(category)
2416 Если all_user_category
2417   Вызывает remove_category_button.setEnabled(True)
2418   Вызывает remove_category_button.setToolTip('')
```

<a id="sym-2113016"></a>

## _create_widgets::on_logging_model_modified

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2423 · function

```
_create_widgets::on_logging_model_modified(override_device_name=None)
```

AST · строки 2423–2427

```
2424 Записывает в category_verbosities значение model.category_verbosities
2425 Вызывает self._on_widget_value_changed( category_verbosities, override_device_name=override_device_name)
```

<a id="sym-2113017"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2449 · function

```
_on_setting_changed( self, new_value, override_device_name: Optional[str] = None)
```

AST · строки 2449–2459

```
2453 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
2454 Если not widget
2455   Завершает вызов без значения
2457 Записывает в old_value значение widget.model().category_verbosities
2458 Если new_value != old_value
2459   Записывает в widget.model().category_verbosities значение new_value
```

<a id="sym-2113018"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2464 · function

```
__init__(self, *args, **kwargs)
```

AST · строки 2464–2470

```
2466 Вызывает super().__init__( *args, possible_values=list(self.generate_possible_addresses()), **kwargs )
```

<a id="sym-2113019"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2472 · function

```
NonScrollableComboBox _create_widgets( self, override_device_name: Optional[str] = None )
```

AST · строки 2472–2490

```
2475 Обновляет combo операцией : NonScrollableComboBox = с super()._create_widgets( override_device_name, widget_class=sb_widgets.AddressComboBox)
2478 Вызывает combo.setInsertPolicy(QtWidgets.QComboBox.InsertPolicy.NoInsert)
2480 Записывает в cur_value значение self.get_value(override_device_name)
2481 Если combo.findText(cur_value, QtCore.Qt.MatchFlag.MatchExactly) == -1
2482   Вызывает combo.addItem(str(cur_value), cur_value)
2483   Вызывает combo.setCurrentIndex(combo.findText(cur_value))
2485 Вызывает combo.lineEdit().editingFinished.connect( lambda: self._validate_and_commit_address(combo, override_device_name) )
2490 Возвращает combo
```

<a id="sym-2113020"></a>

## _validate_and_commit_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2492 · function

```
_validate_and_commit_address( self, combo: NonScrollableComboBox, override_device_name: str)
```

AST · строки 2492–2495

```
2494 Записывает в address_str значение combo.lineEdit().text()
2495 Вызывает self._on_widget_value_changed(address_str, override_device_name=override_device_name)
```

<a id="sym-2113021"></a>

## generate_possible_addresses

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2497 · function

```
generate_possible_addresses(self)
```

AST · строки 2497–2498

```
2498 Возвращает set[str]()
```

<a id="sym-2113022"></a>

## is_valid_unicast_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2501 · function

```
is_valid_unicast_address(address)
```

AST · строки 2501–2525

```
2503 Если address.startswith("169.254")
2504   Вызывает LOGGER.warning(f'Detected link assigned address {address}.  This address is not reachable outside the local link adapter. Please check your settings.')
2506 Если address == '0.0.0.0'
2507   Вызывает LOGGER.error('The IF_ANY address, 0.0.0.0, is not a valid switchboard unicast address.')
2508   Возвращает False
2510 Записывает в split_addr значение address.split('.')
2511 Если len(split_addr) != 4
2512   Вызывает LOGGER.error(f'Unicast address ({address}) does not contain four parts.')
2513   Возвращает False
2515 Цикл — for part in reversed(split_addr)
2516   Если not part.isdigit() or part == '255'
2517     Вызывает LOGGER.error(f'Broadcast-like addresses are not allowed.')
2518     Возвращает False
2520 Записывает в classA_part значение int(split_addr[0])
2521 Если classA_part >= 224 and classA_part <= 239
2522   Вызывает LOGGER.error(f'Unicast address {address} is a multicast address and not valid.')
2523   Возвращает False
2525 Возвращает True
```

<a id="sym-2113023"></a>

## is_local_classC_ip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2528 · function

```
is_local_classC_ip(address)
```

AST · строки 2528–2531

```
2529 Если address.startswith("192.")
2530   Возвращает True
2531 Возвращает False
```

<a id="sym-2113024"></a>

## is_local_classA_ip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2534 · function

```
is_local_classA_ip(address)
```

AST · строки 2534–2537

```
2535 Если address.startswith("10.")
2536   Возвращает True
2537 Возвращает False
```

<a id="sym-2113025"></a>

## check_and_fix_bad_ip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2541 · function

```
check_and_fix_bad_ip(self)
```

AST · строки 2541–2569

```
2543 Записывает в orig_value значение self.get_value()
2545 Если is_valid_unicast_address(orig_value)
2546   Завершает вызов без значения
2548 Записывает в addresses значение self.generate_possible_addresses()
2550 Вложенное определение — def iterate_over_addresses():
2562 Записывает в new_value значение "127.0.0.1"
2563 Цикл — for addr in iterate_over_addresses()
2564   Если is_valid_unicast_address(addr)
2565     Записывает в new_value значение addr
2566     Выходит из ближайшего цикла или switch — break
2568 Вызывает LOGGER.error(f'{orig_value} is not a valid IP address changing default IP to {new_value}')
2569 Вызывает self.update_value(new_value)
```

<a id="sym-2113026"></a>

## check_and_fix_bad_ip::iterate_over_addresses

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2550 · function

```
check_and_fix_bad_ip::iterate_over_addresses()
```

AST · строки 2550–2559

```
2551 Записывает в classC значение filter(lambda x: is_local_classC_ip(x), addresses)
2552 Записывает в classA значение filter(lambda x: is_local_classA_ip(x), addresses)
2553 Записывает в other значение filter(lambda x: not is_local_classC_ip(x) and not is_local_classA_ip(x), addresses)
2554 Цикл — for ip in classC
2555   Передаёт управление итератору — yield ip
2556 Цикл — for ip in classA
2557   Передаёт управление итератору — yield ip
2558 Цикл — for ip in other
2559   Передаёт управление итератору — yield ip
```

<a id="sym-2113027"></a>

## generate_possible_addresses

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2571 · function

```
generate_possible_addresses(self)
```

AST · строки 2571–2578

```
2572 Записывает в addresses значение set[str]()
2573 Цикл — for address in socket.getaddrinfo(socket.gethostname(), None, socket.AF_INET)
2574   Вызывает addresses.add(str(address[4][0]))
2575 Вызывает addresses.add('127.0.0.1')
2576 Вызывает addresses.add('localhost')
2577 Вызывает addresses.add(socket.gethostname())
2578 Возвращает addresses
```

<a id="sym-2113028"></a>

## validate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2614 · function

```
validate(self, input, pos)
```

AST · строки 2614–2620

```
2615 Защищённый блок — try
2616   Вызывает CONFIG_MGR.get_absolute_config_path(input)
2617   Обработчик исключения — except Exception
2618     Возвращает QtGui.QValidator.Intermediate
2620 Возвращает QtGui.QValidator.Acceptable
```

<a id="sym-2113029"></a>

## push_saving_allowed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2639 · function

```
push_saving_allowed(self, value)
```

AST · строки 2639–2643

```
2640 Операция — ''' Sets a new state of saving allowed, but pushes current to the stack
    '''
2642 Вызывает self.saving_allowed_fifo.append(self.saving_allowed)
2643 Записывает в self.saving_allowed значение value
```

<a id="sym-2113030"></a>

## pop_saving_allowed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2645 · function

```
pop_saving_allowed(self)
```

AST · строки 2645–2648

```
2646 Операция — ''' Restores saving_allowed flag from the stack
    '''
2648 Записывает в self.saving_allowed значение self.saving_allowed_fifo.pop()
```

<a id="sym-2113031"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2650 · function

```
__init__(self)
```

AST · строки 2650–2651

```
2651 Обновляет self.file_path операцией : pathlib.Path | None = с None
```

<a id="sym-2113032"></a>

## init_with_file_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2653 · function

```
init_with_file_path(self, file_path: Union[str, pathlib.Path])
```

AST · строки 2653–2702

```
2654 Если file_path
2655   Защищённый блок — try
2656     Записывает в self.file_path значение CONFIG_MGR.get_absolute_config_path(file_path)
2659     В контексте — with open(self.file_path, encoding='utf-8') as f
2660       Вызывает LOGGER.debug(f'Loading Config {self.file_path}')
2661       Записывает в data значение json.load(f)
2663     Обработчик исключения — except (ConfigPathError, FileNotFoundError) as e
2664       Вызывает LOGGER.error(f'Config: {e}')
2665       Записывает в self.file_path значение None
2666       Записывает в data значение {}
2667     Обработчик исключения — except ValueError: # The original file will be overwritten
2669       Вызывает self._backup_corrupted_config(str(self.file_path))
2670       Записывает в data значение {}
2671 Иначе
2672   Записывает в self.file_path значение None
2673   Записывает в data значение {}
2675 Вызывает self.init_switchboard_settings(data)
2676 Вызывает self.init_sblhelper_settings(data)
2677 Вызывает self.init_project_settings(data)
2678 Вызывает self.init_plugin_tracking()
2679 Вызывает self.init_unreal_insights(data)
2680 Вызывает self.init_muserver(data)
2685 Записывает в all_settings значение [setting for _, setting in self.basic_project_settings.items()] \ + [setting for _, setting in self.osc_settings.items()] \ + [setting for _, setting in self.source_control_settings.items()] \ + [setting for _, setting in self.unreal_insight_settings.items()] \ + [setting for _, setting in self.mu_settings.items()]
2691 Цикл — for setting in all_settings
2692   Вызывает setting.signal_setting_changed.connect(lambda: self.save())
2693   Вызывает setting.signal_setting_overridden.connect( self.on_device_override_changed)
2697 Записывает в self.SWITCHBOARD_DIR значение os.path.abspath( os.path.join(os.path.dirname(os.path.abspath(__file__)), '../'))
2700 Записывает в self.CURRENT_LEVEL значение data.get('current_level', DEFAULT_MAP_TEXT)
2702 Вызывает self.init_devices(data)
```

<a id="sym-2113033"></a>

## _backup_corrupted_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2704 · function

```
_backup_corrupted_config(self, original_file_path: str)
```

AST · строки 2704–2721

```
2705 Записывает в directory_name значение os.path.dirname(original_file_path)
2706 Записывает в original_file_name значение os.path.basename(original_file_path)
2707 Записывает в new_file_name значение original_file_name.replace(".", "_corrupted_backup.")
2709 Вызывает LOGGER.error(f'{original_file_name} has invalid JSON format. Creating default...')
2710 Записывает в answer значение QtWidgets.QMessageBox.question( None, 'Invalid project settings', f'Config file { original_file_name } is invalid JSON and will be replaced by a new default JSON config.' f'\n\nDo you want to save a backup named { new_file_name }?', QtWidgets.QMessageBox.Yes | QtWidgets.QMessageBox.No )
2717 Если answer == QtWidgets.QMessageBox.Yes
2718   Записывает в new_file_path значение os.path.join(directory_name, new_file_name)
2719   Если os.path.exists(new_file_path)
2720     Вызывает os.remove(new_file_path)
2721   Вызывает shutil.copy(original_file_path, new_file_path)
```

<a id="sym-2113034"></a>

## init_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2723 · function

```
init_devices(self, data={})
```

AST · строки 2723–2752

```
2724 Операция — ''' '''
2726 Записывает в self._device_data_from_config значение {}
2727 Записывает в self._plugin_data_from_config значение {}
2728 Записывает в self._device_settings значение {}
2729 Записывает в self._plugin_settings значение {}
2733 Цикл — for device_type, devices in data.get('devices', {}).items()
2734   Цикл — for device_name, data in devices.items()
2735     Если device_name == 'settings'
2736       Записывает в self._plugin_data_from_config[device_type] значение data
2737     Иначе
2739       Если 'ip_address' in data
2740         Записывает в address значение data['ip_address']
2741         Операция — del data['ip_address']
2742       Иначе
2743         Записывает в address значение data['address']
2745       Записывает в device_data значение { 'name': device_name, 'address': address }
2749       Записывает в device_data['kwargs'] значение { k: v for (k, v) in data.items() if k != 'address'}
2751       Вызывает self._device_data_from_config.setdefault( device_type, []).append(device_data)
```

<a id="sym-2113035"></a>

## init_plugin_tracking

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2754 · function

```
init_plugin_tracking(self)
```

AST · строки 2754–2768

```
2755 Операция — ''' Initializes the plugin manager '''
2757 Записывает в engine_dir значение self.ENGINE_DIR.get_value()
2758 Записывает в uproj_path значение self.UPROJECT_PATH.get_value()
2760 Записывает в self.ue_plugin_mgr значение UnrealPluginManager()
2761 Вызывает self.ue_plugin_mgr.set_engine_dir(Path(engine_dir) if engine_dir else None)
2762 Вызывает self.ue_plugin_mgr.set_uproject_path(Path(uproj_path) if uproj_path else None)
2764 Вызывает self.ENGINE_DIR.signal_setting_changed.connect( lambda _, new: self.ue_plugin_mgr.set_engine_dir(Path(new)))
2767 Вызывает self.UPROJECT_PATH.signal_setting_changed.connect( lambda _, new: self.ue_plugin_mgr.set_uproject_path(Path(new)))
```

<a id="sym-2113036"></a>

## init_new_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2770 · function

```
init_new_config(self, file_path: Union[str, pathlib.Path], uproject, engine_dir, p4_settings)
```

AST · строки 2770–2798

```
2771 Операция — ''' Initialize new configuration '''
2774 Записывает в self.file_path значение CONFIG_MGR.get_absolute_config_path(file_path)
2776 Записывает в basic_project_settings значение { "project_name": self.file_path.stem, "uproject": uproject, "engine_dir": engine_dir, }
2782 Вызывает self.init_switchboard_settings()
2783 Вызывает self.init_sblhelper_settings()
2784 Вызывает self.init_project_settings(basic_project_settings | p4_settings)
2785 Вызывает self.init_plugin_tracking()
2786 Вызывает self.init_unreal_insights()
2787 Вызывает self.init_muserver()
2789 Записывает в self.CURRENT_LEVEL значение DEFAULT_MAP_TEXT
2791 Вызывает self.init_plugin_tracking()
2792 Вызывает self.init_devices()
2794 Вызывает LOGGER.info(f"Creating new config saved in {self.file_path}")
2795 Вызывает self.save()
2797 Записывает в SETTINGS.CONFIG значение self.file_path
2798 Вызывает SETTINGS.save()
```

<a id="sym-2113037"></a>

## init_switchboard_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2800 · function

```
init_switchboard_settings(self, data={})
```

AST · строки 2800–2809

```
2801 Записывает в self.switchboard_settings значение { "listener_exe": StringSetting( attr_name="listener_exe", nice_name="Listener Executable Name", value=data.get('listener_exe', 'SwitchboardListener') ) }
2809 Записывает в self.LISTENER_EXE значение self.switchboard_settings["listener_exe"]
```

<a id="sym-2113038"></a>

## init_sblhelper_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2811 · function

```
init_sblhelper_settings(self, data={})
```

AST · строки 2811–2822

```
2812 Записывает в self.sblhelper_settings значение { "sblhelper_exe": StringSetting( attr_name="sblhelper_exe", nice_name="Gpu Clocker Executable Name", value=data.get('sblhelper_exe', 'SwitchboardListenerHelper'), tool_tip="Name of the executable that SwitchboardListener can communicate with to lock Gpu clocks.", show_ui=True if sys.platform in ('win32', 'linux') else False # Gpu Clocker is available in select platforms ) }
2822 Записывает в self.SBLHELPER_EXE значение self.sblhelper_settings["sblhelper_exe"]
```

<a id="sym-2113039"></a>

## init_project_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2824 · function

```
init_project_settings(self, data={})
```

AST · строки 2824–2979

```
2825 Записывает в self.basic_project_settings значение { "project_name": StringSetting( "project_name", "Project Name", data.get('project_name', 'Default'), category="General Settings", ), "uproject": FilePathSetting( "uproject", "uProject Path", data.get('uproject', ''), tool_tip="Path to uProject", category="General Settings", ), "engine_dir": DirectoryPathSetting( "engine_dir", "Engine Directory", data.get('engine_dir', ''), tool_tip="Path to UE 'Engine' directory", category="General Settings", ), 'engine_sync_method': OptionSetting( "engine_sync_method", "Engine Sync Method", EngineSyncMethod.Use_Existing.value, possible_values=[p.value for p in EngineSyncMethod], category="Source Control Settings", ), "maps_path": StringSetting( "maps_path", "Map Path", data.get('maps_path', ''), placeholder_text="Maps", tool_tip="Relative path from Content folder that contains maps to launch into.", category="General Settings", ), "maps_filter": StringSetting( "maps_filter", "Map Filter", data.get('maps_filter', '*.umap'), placeholder_text="*.umap", tool_tip="Walk every file in the Map Path and run a fnmatch to filter the file names", category="General Settings", ), 'maps_plugin_filters': StringListSetting( "maps_plugin_filters", "Map Plugin Filters", data.get('maps_plugin_filters', []), tool_tip=( "DEPRECATED: Use 'Content Plugin Filters' instead' - " "Plugins whose name matches any of these filters will " "also be searched for maps."), show_ui=False, migrate_data=migrate_comma_separated_string_to_list, category="General Settings", ), 'content_plugin_filters': StringListSetting( "content_plugin_filters", "Content Plugin Filters", # "Upgrade" from the deprecated "maps_plugin_filters". data.get( 'content_plugin_filters', data.get('maps_plugin_filters', [])), tool_tip=( "Plugins that match any of these filters will also be " "searched when populating fields in Switchboard (e.g. " "levels, nDisplay configs, etc.).\n" "\n" "Each value can be either a plugin name, or a relative or " "absolute path to a plugin directory. Relative paths " "should be relative to the directory containing the " ".uproject file."), migrate_data=migrate_comma_separated_string_to_list, category="General Settings", ), }
2902 Если 'engine_sync_method' in data
2903   Вызывает self.basic_project_settings["engine_sync_method"].update_value(data.get('engine_sync_method'))
2905 Иначе, если data.get('build_engine', False)
2906   Вызывает self.basic_project_settings["engine_sync_method"].update_value(EngineSyncMethod.Build_Engine.value)
2908 Записывает в self.UPROJECT_PATH значение self.basic_project_settings["uproject"]
2911 Если SBCache().query_project(self.UPROJECT_PATH.get_value())
2912   Записывает в self.PROJECTWASINCACHE значение True
2913 Иначе
2914   Записывает в self.PROJECTWASINCACHE значение False
2916 Записывает в self.PROJECT_NAME значение self.basic_project_settings["project_name"]
2917 Записывает в self.ENGINE_DIR значение self.basic_project_settings["engine_dir"]
2918 Записывает в self.ENGINE_SYNC_METHOD значение self.basic_project_settings["engine_sync_method"]
2919 Записывает в self.MAPS_PATH значение self.basic_project_settings["maps_path"]
2920 Записывает в self.MAPS_FILTER значение self.basic_project_settings["maps_filter"]
2921 Записывает в self.CONTENT_PLUGIN_FILTERS значение ( self.basic_project_settings["content_plugin_filters"])
2924 Записывает в self.osc_settings значение { 'osc_server_port': IntSetting( attr_name='osc_server_port', nice_name='Internal OSC Server Port', value=data.get('osc_server_port', 6000), tool_tip=( 'The port on which Switchboard listens for incoming OSC ' 'connections from other devices/applications.') ) }
2935 Записывает в self.OSC_SERVER_PORT значение self.osc_settings["osc_server_port"]
2937 Записывает в self.source_control_settings значение { "p4_enabled": BoolSetting( "p4_enabled", "Perforce Enabled", data.get("p4_enabled", False), tool_tip="Toggle Perforce support for the entire application", category="Source Control Settings", ), "source_control_workspace": StringSetting( "source_control_workspace", "Workspace", data.get("source_control_workspace", ""), tool_tip="SourceControl Workspace/Branch", category="Source Control Settings", ), "project_workspace": StringSetting( "project_workspace", "Project Workspace Override", data.get("project_workspace", ""), tool_tip="Only use if different to the Engine workspace", category="Source Control Settings", ), "p4_sync_path": PerforcePathSetting( "p4_sync_path", "Perforce Project Path", data.get("p4_sync_path", ''), placeholder_text="//UE/Project", category="Source Control Settings", ), "p4_engine_path": PerforcePathSetting( "p4_engine_path", "Perforce Engine Path", data.get("p4_engine_path", ''), placeholder_text="//UE/Project/Engine", category="Source Control Settings", ) }
2973 Записывает в self.P4_ENABLED значение self.source_control_settings["p4_enabled"]
2974 Записывает в self.SOURCE_CONTROL_WORKSPACE значение self.source_control_settings["source_control_workspace"]
2975 Записывает в self.PROJECT_WORKSPACE значение self.source_control_settings["project_workspace"]
2976 Обновляет self.P4_PROJECT_PATH операцией : PerforcePathSetting = с self.source_control_settings["p4_sync_path"]
2977 Обновляет self.P4_ENGINE_PATH операцией : PerforcePathSetting = с self.source_control_settings["p4_engine_path"]
2979 Вызывает self.P4_PROJECT_PATH.truncate_files_with_extensions.append('.uproject')
```

<a id="sym-2113040"></a>

## init_unreal_insights

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2981 · function

```
init_unreal_insights(self, data={})
```

AST · строки 2981–3002

```
2982 Записывает в self.unreal_insight_settings значение { "tracing_enabled": BoolSetting( "tracing_enabled", "Unreal Insights Tracing State", data.get("tracing_enabled", False), ), "tracing_args": StringSetting( "tracing_args", "Unreal Insights Tracing Args", data.get('tracing_args', 'default,concert,messaging,tasks') ), "tracing_stat_events": BoolSetting( "tracing_stat_events", "Unreal Insights Tracing with Stat Events", data.get('tracing_stat_events', True) ) }
3000 Записывает в self.INSIGHTS_TRACE_ENABLE значение self.unreal_insight_settings["tracing_enabled"]
3001 Записывает в self.INSIGHTS_TRACE_ARGS значение self.unreal_insight_settings["tracing_args"]
3002 Записывает в self.INSIGHTS_STAT_EVENTS значение self.unreal_insight_settings["tracing_stat_events"]
```

<a id="sym-2113041"></a>

## default_mu_server_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3004 · function

```
default_mu_server_name(self)
```

AST · строки 3004–3006

```
3005 Операция — ''' Returns default server name based on current settings '''
3006 Возвращает f'{self.PROJECT_NAME.get_value()}_MU_Server'
```

<a id="sym-2113042"></a>

## default_mu_session_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3008 · function

```
default_mu_session_name(self)
```

AST · строки 3008–3012

```
3009 Операция — ''' Returns default session name based on current settings '''
3010 Записывает в project_name значение self.PROJECT_NAME.get_value()
3011 Записывает в date_str значение datetime.datetime.now().strftime('%y%m%d')
3012 Возвращает f'MU_{project_name}_{date_str}_1'
```

<a id="sym-2113043"></a>

## init_muserver

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3014 · function

```
init_muserver(self, data={})
```

AST · строки 3014–3126

```
3015 Записывает в self.mu_settings значение { "muserver_server_name": StringSetting( "muserver_server_name", "Server name", data.get('muserver_server_name', self.default_mu_server_name()), tool_tip="The name that will be given to the server" ), "muserver_command_line_arguments": StringSetting( "muserver_command_line_arguments", "Command Line Args", data.get('muserver_command_line_arguments', ''), tool_tip="Additional command line arguments to pass to multiuser" ), "muserver_endpoint": StringSetting( "muserver_endpoint", "Unicast Endpoint", data.get('muserver_endpoint', ':9030') ), "udpmessaging_multicast_endpoint": StringSetting( attr_name='udpmessaging_multicast_endpoint', nice_name='Multicast Endpoint', value=data.get('muserver_multicast_endpoint', '230.0.0.1:6666'), tool_tip=( 'Multicast group and port (-UDPMESSAGING_TRANSPORT_MULTICAST) ' 'in the {address}:{port} endpoint format. The multicast group address ' 'must be in the range 224.0.0.0 to 239.255.255.255.'), ), "multiuser_exe": StringSetting( "multiuser_exe", "Multiuser Executable Name", data.get('multiuser_exe', 'UnrealMultiUserServer') ), "multiuserslate_exe": StringSetting( "multiuserslate_exe", "Multiuser Slate Executable Name", data.get('multiuserslate_exe', 'UnrealMultiUserSlateServer') ), "muserver_archive_dir": DirectoryPathSetting( "muserver_archive_dir", "Directory for Saved Archives", data.get('muserver_archive_dir', '') ), "muserver_working_dir": DirectoryPathSetting( "muserver_working_dir", "Directory for Live Sessions", data.get('muserver_working_dir', '') ), "muserver_filesharing_srv": DirectoryPathSetting( "muserver_filesharing_srv", "Directory or URI for File Sharing Service", data.get('muserver_filesharing_srv', '') ), "muserver_filesharing_enabled": BoolSetting( "muserver_filesharing_enabled", "Use File Sharing Service", data.get('muserver_filesharing_enabled', False) ), "muserver_auto_launch": BoolSetting( "muserver_auto_launch", "Auto Launch", data.get('muserver_auto_launch', True) ), "muserver_slate_mode": BoolSetting( "muserver_slate_mode", "Launch Multi-user server in UI mode", data.get('muserver_slate_mode', True) ), "muserver_clean_history": BoolSetting( "muserver_clean_history", "Clean History", data.get('muserver_clean_history', False) ), "muserver_auto_build": BoolSetting( "muserver_auto_build", "Auto Build", data.get('muserver_auto_build', True) ), "muserver_auto_endpoint": BoolSetting( "muserver_auto_endpoint", "Auto Endpoint", data.get('muserver_auto_endpoint', True) ), "muserver_auto_join": BoolSetting( "muserver_auto_join", "Unreal Multi-user Server Auto-join", data.get('muserver_auto_join', True) ), "muserver_session_name": StringSetting( "muserver_session_name", "Session Name", data.get('muserver_session_name', self.default_mu_session_name()), tool_tip="The name of the multi-user session" ) }
3110 Записывает в self.MUSERVER_SERVER_NAME значение self.mu_settings["muserver_server_name"]
3111 Записывает в self.MUSERVER_COMMAND_LINE_ARGUMENTS значение self.mu_settings["muserver_command_line_arguments"]
3112 Записывает в self.MUSERVER_ENDPOINT значение self.mu_settings["muserver_endpoint"]
3113 Записывает в self.MUSERVER_MULTICAST_ENDPOINT значение self.mu_settings["udpmessaging_multicast_endpoint"]
3114 Записывает в self.MULTIUSER_SERVER_EXE значение self.mu_settings["multiuser_exe"]
3115 Записывает в self.MULTIUSER_SLATE_SERVER_EXE значение self.mu_settings["multiuserslate_exe"]
3116 Записывает в self.MUSERVER_AUTO_LAUNCH значение self.mu_settings["muserver_auto_launch"]
3117 Записывает в self.MUSERVER_SLATE_MODE значение self.mu_settings["muserver_slate_mode"]
3118 Записывает в self.MUSERVER_CLEAN_HISTORY значение self.mu_settings["muserver_clean_history"]
3119 Записывает в self.MUSERVER_AUTO_BUILD значение self.mu_settings["muserver_auto_build"]
3120 Записывает в self.MUSERVER_AUTO_ENDPOINT значение self.mu_settings["muserver_auto_endpoint"]
3121 Записывает в self.MUSERVER_AUTO_JOIN значение self.mu_settings["muserver_auto_join"]
3122 Записывает в self.MUSERVER_WORKING_DIR значение self.mu_settings["muserver_working_dir"]
3123 Записывает в self.MUSERVER_ARCHIVE_DIR значение self.mu_settings["muserver_archive_dir"]
3124 Записывает в self.MUSERVER_SESSION_NAME значение self.mu_settings["muserver_session_name"]
3125 Записывает в self.MUSERVER_FILESHARING_SRV значение self.mu_settings["muserver_filesharing_srv"]
3126 Записывает в self.MUSERVER_FILESHARING_ENABLED значение self.mu_settings["muserver_filesharing_enabled"]
```

<a id="sym-2113044"></a>

## save_unreal_insights

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3128 · function

```
save_unreal_insights(self, data)
```

AST · строки 3128–3131

```
3129 Записывает в data['tracing_enabled'] значение self.INSIGHTS_TRACE_ENABLE.get_value()
3130 Записывает в data['tracing_args'] значение self.INSIGHTS_TRACE_ARGS.get_value()
3131 Записывает в data['tracing_stat_events'] значение self.INSIGHTS_STAT_EVENTS.get_value()
```

<a id="sym-2113045"></a>

## save_muserver

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3133 · function

```
save_muserver(self, data)
```

AST · строки 3133–3150

```
3134 Записывает в data["muserver_command_line_arguments"] значение self.MUSERVER_COMMAND_LINE_ARGUMENTS.get_value()
3135 Записывает в data["muserver_server_name"] значение self.MUSERVER_SERVER_NAME.get_value()
3136 Записывает в data["muserver_endpoint"] значение self.MUSERVER_ENDPOINT.get_value()
3137 Записывает в data["multiuser_exe"] значение self.MULTIUSER_SERVER_EXE.get_value()
3138 Записывает в data["multiuserslate_exe"] значение self.MULTIUSER_SLATE_SERVER_EXE.get_value()
3139 Записывает в data["muserver_auto_launch"] значение self.MUSERVER_AUTO_LAUNCH.get_value()
3140 Записывает в data["muserver_slate_mode"] значение self.MUSERVER_SLATE_MODE.get_value()
3141 Записывает в data["muserver_clean_history"] значение self.MUSERVER_CLEAN_HISTORY.get_value()
3142 Записывает в data["muserver_auto_build"] значение self.MUSERVER_AUTO_BUILD.get_value()
3143 Записывает в data["muserver_auto_endpoint"] значение self.MUSERVER_AUTO_ENDPOINT.get_value()
3144 Записывает в data["muserver_multicast_endpoint"] значение self.MUSERVER_MULTICAST_ENDPOINT.get_value()
3145 Записывает в data["muserver_auto_join"] значение self.MUSERVER_AUTO_JOIN.get_value()
3146 Записывает в data["muserver_archive_dir"] значение self.MUSERVER_ARCHIVE_DIR.get_value()
3147 Записывает в data["muserver_working_dir"] значение self.MUSERVER_WORKING_DIR.get_value()
3148 Записывает в data["muserver_session_name"] значение self.MUSERVER_SESSION_NAME.get_value()
3149 Записывает в data["muserver_filesharing_srv"] значение self.MUSERVER_FILESHARING_SRV.get_value()
3150 Записывает в data["muserver_filesharing_enabled"] значение self.MUSERVER_FILESHARING_ENABLED.get_value()
```

<a id="sym-2113046"></a>

## load_plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3153 · function

```
load_plugin_settings(self, device_type, settings)
```

AST · строки 3153–3164

```
3154 Операция — ''' Updates plugin settings values with those read from the config file.
    '''
3157 Записывает в loaded_settings значение self._plugin_data_from_config.get(device_type, [])
3159 Если loaded_settings
3160   Цикл — for setting in settings
3161     Если setting.attr_name in loaded_settings
3162       Записывает в value значение loaded_settings[setting.attr_name]
3163       Вызывает setting.update_value_from_config(value)
3164   Операция — del self._plugin_data_from_config[device_type]
```

<a id="sym-2113047"></a>

## register_plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3166 · function

```
register_plugin_settings(self, device_type, settings)
```

AST · строки 3166–3173

```
3168 Записывает в self._plugin_settings[device_type] значение settings
3170 Цикл — for setting in settings
3171   Вызывает setting.signal_setting_changed.connect(lambda: self.save())
3172   Вызывает setting.signal_setting_overridden.connect( self.on_device_override_changed)
```

<a id="sym-2113048"></a>

## register_device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3175 · function

```
register_device_settings( self, device_type, device_name, settings, overrides)
```

AST · строки 3175–3181

```
3177 Записывает в self._device_settings[(device_type, device_name)] значение ( settings, overrides)
3180 Цикл — for setting in settings
3181   Вызывает setting.signal_setting_changed.connect(lambda: self.save())
```

<a id="sym-2113049"></a>

## on_device_override_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3183 · function

```
on_device_override_changed(self, device_name, old_value, override)
```

AST · строки 3183–3190

```
3188 Записывает в known_devices значение [name for (_, name) in self._device_settings.keys()]
3189 Если device_name in known_devices
3190   Вызывает self.save()
```

<a id="sym-2113050"></a>

## replace

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3192 · function

```
replace(self, new_config_path: Union[str, pathlib.Path])
```

AST · строки 3192–3205

```
3193 Операция — """
    Move the file.

    If a file already exists at the new path, it will be overwritten.
    """
3198 Записывает в new_config_path значение CONFIG_MGR.get_absolute_config_path(new_config_path)
3200 Если self.file_path
3201   Вызывает new_config_path.parent.mkdir(parents=True, exist_ok=True)
3202   Вызывает shutil.move(self.file_path, new_config_path)
3204 Записывает в self.file_path значение new_config_path
3205 Вызывает self.save()
```

<a id="sym-2113051"></a>

## save_as

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3207 · function

```
save_as(self, new_config_path: Union[str, pathlib.Path])
```

AST · строки 3207–3229

```
3208 Операция — """
    Copy the file.

    If a file already exists at the new path, it will be overwritten.
    """
3213 Записывает в new_config_path значение CONFIG_MGR.get_absolute_config_path(new_config_path)
3215 Записывает в new_project_name значение new_config_path.stem
3217 Если self.file_path
3218   Вызывает new_config_path.parent.mkdir(parents=True, exist_ok=True)
3219   Вызывает shutil.copyfile(src=self.file_path, dst=new_config_path)
3222   Если self.PROJECT_NAME.get_value() != self.file_path.stem
3223     Записывает в new_project_name значение self.file_path.stem
3225 Записывает в self.file_path значение new_config_path
3227 Вызывает self.PROJECT_NAME.update_value(new_project_name)
3229 Вызывает self.save()
```

<a id="sym-2113052"></a>

## save

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3231 · function

```
save(self)
```

AST · строки 3231–3319

```
3232 Если not self.file_path or not self.saving_allowed
3233   Завершает вызов без значения
3235 Записывает в data значение {}
3238 Записывает в data['project_name'] значение self.PROJECT_NAME.get_value()
3239 Записывает в data['uproject'] значение self.UPROJECT_PATH.get_value()
3240 Записывает в data['engine_dir'] значение self.ENGINE_DIR.get_value()
3241 Записывает в data['engine_sync_method'] значение self.ENGINE_SYNC_METHOD.get_value()
3242 Записывает в data["maps_path"] значение self.MAPS_PATH.get_value()
3243 Записывает в data["maps_filter"] значение self.MAPS_FILTER.get_value()
3244 Записывает в data["content_plugin_filters"] значение ( self.CONTENT_PLUGIN_FILTERS.get_value())
3246 Записывает в data["listener_exe"] значение self.LISTENER_EXE.get_value()
3247 Записывает в data["sblhelper_exe"] значение self.SBLHELPER_EXE.get_value()
3249 Вызывает self.save_unreal_insights(data)
3252 Записывает в data["osc_server_port"] значение self.OSC_SERVER_PORT.get_value()
3255 Записывает в data["p4_enabled"] значение self.P4_ENABLED.get_value()
3256 Записывает в data["p4_sync_path"] значение self.P4_PROJECT_PATH.get_value()
3257 Записывает в data["p4_engine_path"] значение self.P4_ENGINE_PATH.get_value()
3258 Записывает в data["source_control_workspace"] значение (self.SOURCE_CONTROL_WORKSPACE.get_value())
3259 Записывает в data["project_workspace"] значение (self.PROJECT_WORKSPACE.get_value())
3261 Вызывает self.save_muserver(data)
3264 Записывает в data["current_level"] значение self.CURRENT_LEVEL
3267 Записывает в data["devices"] значение {}
3270 Цикл — for device_type, plugin_settings in self._plugin_settings.items()
3272   Если not plugin_settings
3273     Переходит к следующей итерации — continue
3275   Записывает в settings значение {}
3277   Цикл — for setting in plugin_settings
3278     Записывает в settings[setting.attr_name] значение setting.get_value_json()
3280   Записывает в data["devices"][device_type] значение { "settings": settings, }
3285 Цикл — for (device_type, device_name), (settings, overrides) in \ self._device_settings.items()
3288   Если device_type not in data["devices"].keys()
3289     Записывает в data["devices"][device_type] значение {}
3291   Записывает в serialized_settings значение {}
3293   Цикл — for setting in settings
3294     Записывает в value значение setting.get_value_json()
3295     Записывает в serialized_settings[setting.attr_name] значение value
3297   Цикл — for setting in overrides
3298     Если setting.is_overridden(device_name)
3299       Записывает в value значение setting.get_value_json(device_name)
3300       Записывает в serialized_settings[setting.attr_name] значение value
3302   Записывает в data["devices"][device_type][device_name] значение serialized_settings
3305 Записывает в temp_buf значение io.StringIO()
3306 Защищённый блок — try
3307   Вызывает json.dump(data, temp_buf, indent=4)
3308   Обработчик исключения — except Exception as exc
3309     Вызывает LOGGER.error('Error while serializing config', exc_info=exc)
3310     Завершает вызов без значения
3312 Защищённый блок — try
3313   Вызывает self.file_path.parent.mkdir(parents=True, exist_ok=True)
3314   В контексте — with open(self.file_path, 'w', encoding='utf-8') as f
3315     Вызывает temp_buf.seek(0)
3316     Вызывает shutil.copyfileobj(temp_buf, f)
3317     Вызывает LOGGER.debug(f'Config File: {self.file_path} updated')
3318   Обработчик исключения — except Exception as exc
3319     Вызывает LOGGER.error('Error writing config to disk', exc_info=exc)
```

<a id="sym-2113053"></a>

## on_device_name_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3321 · function

```
on_device_name_changed(self, old_name, new_name)
```

AST · строки 3321–3339

```
3322 Записывает в old_key значение None
3325 Цикл — for (device_type, device_name), (_, overrides) in \ self._device_settings.items()
3327   Если device_name == old_name
3328     Записывает в old_key значение (device_type, old_name)
3330     Цикл — for setting in overrides
3331       Вызывает setting.on_device_name_changed(old_name, new_name)
3332     Выходит из ближайшего цикла или switch — break
3334 Если old_key is not None
3335   Записывает в new_key значение (old_key[0], new_name)
3336   Записывает в self._device_settings[new_key] значение self._device_settings.pop(old_key)
3337   Вызывает self.save()
3338 Иначе
3339   Вызывает LOGGER.warning(f"Device with name '{old_name}' not found in the config's _device_settings")
```

<a id="sym-2113054"></a>

## on_device_removed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3341 · function

```
on_device_removed(self, _, device_type, device_name, update_config)
```

AST · строки 3341–3346

```
3342 Если not update_config
3343   Завершает вызов без значения
3345 Операция — del self._device_settings[(device_type, device_name)]
3346 Вызывает self.save()
```

<a id="sym-2113055"></a>

## get_project_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3348 · function

```
str get_project_dir(self)
```

AST · строки 3348–3354

```
3349 Операция — '''
    Get the root directory of the project.

    This is the directory in which the .uproject file lives.
    '''
3354 Возвращает os.path.dirname(self.UPROJECT_PATH.get_value().replace('"', ''))
```

<a id="sym-2113056"></a>

## get_project_content_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3356 · function

```
str get_project_content_dir(self)
```

AST · строки 3356–3360

```
3357 Операция — '''
    Get the "Content" directory of the project.
    '''
3360 Возвращает os.path.join(self.get_project_dir(), 'Content')
```

<a id="sym-2113057"></a>

## get_unreal_content_plugins

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3362 · function

```
list[UnrealPlugin] get_unreal_content_plugins(self)
```

AST · строки 3362–3392

```
3363 Операция — '''
    Get a list of Unreal Engine plugins that match the current
    Switchboard config's content plugin filter settings. By default, Switchboard searches inside project plugins as well as AdditionalPluginDirectories plugins for assets when populating UI fields such as the level or nDisplay config dropdown menus. Engine/other plugins in which to search for content can be selectively added though using the "Content Plugin Filters" setting. '''
3376 Обновляет unreal_plugins операцией : list[UnrealPlugin] = с []
3377 Обновляет filter_patterns операцией : list[str] = с []
3380 Вызывает unreal_plugins.extend(self.ue_plugin_mgr.enabled_project_plugins)
3382 Цикл — for pattern in self.CONTENT_PLUGIN_FILTERS.get_value()
3383   Если plugin := self.ue_plugin_mgr.get_plugin_by_name(pattern)
3384     Вызывает unreal_plugins.append(plugin)
3385   Иначе
3386     Вызывает filter_patterns.append(pattern)
3388 Если filter_patterns
3389   Вызывает unreal_plugins.extend(UnrealPlugin.from_path_filters( self.UPROJECT_PATH.get_value(), filter_patterns))
3392 Возвращает unreal_plugins
```

<a id="sym-2113058"></a>

## resolve_content_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3394 · function

```
Optional[PurePosixPath] resolve_content_path( self, file_path: Union[Path, str] )
```

AST · строки 3394–3403

```
3398 Операция — '''
    Resolve a file path on the file system to the corresponding content
    path in UE.
    '''
3403 Возвращает self.ue_plugin_mgr.file_to_content_path(file_path)
```

<a id="sym-2113059"></a>

## find_levels

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3405 · function

```
list[str] find_levels(self)
```

AST · строки 3405–3449

```
3408 Записывает в progressDiag значение QtWidgets.QProgressDialog( labelText='Finding levels...', cancelButtonText='Stop', minimum=0, maximum=0, parent=None )
3416 Вызывает progressDiag.setWindowTitle('Unreal Level Finder')
3417 Вызывает progressDiag.setModal(True)
3418 Вызывает progressDiag.setMinimumDuration(1000)
3421 Записывает в stop_event значение threading.Event()
3422 Вызывает progressDiag.canceled.connect(stop_event.set)
3425 Вызывает progressDiag.setWindowFlag(QtCore.Qt.FramelessWindowHint)
3428 Записывает в done_event значение threading.Event()
3429 Записывает в levels значение []
3432 Вложенное определение — def find_level_work():
3436 Записывает в thread значение threading.Thread(target=find_level_work)
3437 Вызывает thread.start()
3440 Цикл с условием — while not done_event.is_set() and not progressDiag.wasCanceled()
3441   Вызывает progressDiag.setValue(progressDiag.value() + 1)
3442   Вызывает QtWidgets.QApplication.processEvents()
3443   Вызывает time.sleep(0.050)
3445 Вызывает progressDiag.close()
3447 Вызывает thread.join()
3449 Возвращает levels
```

<a id="sym-2113060"></a>

## find_levels::find_level_work

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3432 · function

```
find_levels::find_level_work()
```

AST · строки 3432–3434

```
3433 Вызывает self._find_levels(levels, stop_event)
3434 Вызывает done_event.set()
```

<a id="sym-2113061"></a>

## deduce_umap_gamepath_from_filepath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3451 · function

```
Optional[str] deduce_umap_gamepath_from_filepath(self, umap_filepath: Path)
```

AST · строки 3451–3515

```
3452 Операция — '''
    Converts a .umap filepath a gamepath. It does this by finding its nearest "Content"
    ancestor and determining it it belongs to a project or to a uplugin, because that
    determines the root of the gamepath.

    Args:
        umap_filepath (Path):
            The filepath to the level.

    Returns:
        Optional[str]:
            The normalized gamepath string (e.g. "/Game/.../MyMap" or "/SomePlugin/.../MyMap"), 
            or None if something didn't work out. '''
3467 Записывает в parts значение umap_filepath.parts
3470 Защищённый блок — try
3471   Записывает в idx значение len(parts) - 1 - parts[::-1].index("Content")
3472   Обработчик исключения — except ValueError
3473     Вызывает LOGGER.warning(f"No 'Content' folder in path: {umap_filepath}")
3474     Возвращает None
3477 Записывает в rel_parts значение parts[idx+1:]
3479 Если not rel_parts
3480   Вызывает LOGGER.warning(f"No subpath under 'Content' in: {umap_filepath}")
3481   Возвращает None
3483 Записывает в content_dir значение Path(*parts[:idx+1])
3484 Записывает в root_dir значение content_dir.parent
3488 Обновляет prefix операцией : Optional[str] = с None
3490 Если any(root_dir.glob("*.uproject"))
3491   Записывает в prefix значение "/Game"
3492 Иначе
3493   Записывает в plugins значение list(root_dir.glob("*.uplugin"))
3495   Если plugins
3498     Записывает в plugin_name значение plugins[0].stem
3499     Записывает в prefix значение f"/{plugin_name}"
3501   Иначе
3502     Вызывает LOGGER.warning(f"No .uproject or .uplugin under {root_dir}")
3503     Возвращает None
3507 Записывает в relativepath_without_ext значение [ part if not part.lower().endswith(".umap") else part[:-5] for part in rel_parts ]
3513 Записывает в umap_gamepath значение prefix + "/" + "/".join(relativepath_without_ext)
3515 Возвращает umap_gamepath
```

<a id="sym-2113062"></a>

## add_single_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3517 · function

```
List[str] add_single_level(self, umap_gamepath: Path)
```

AST · строки 3517–3545

```
3518 Операция — """
    Add the given to the SBCache.

    Args:
        umap_gamepath (Path):  
            Level's game path
    """
3526 Если not umap_gamepath
3527   Возвращает []
3529 Записывает в path_str значение str(umap_gamepath)
3531 Записывает в current значение self.get_levels()
3532 Записывает в current значение set(current)
3534 Если path_str not in current
3535   Вызывает LOGGER.info(f'Level added via browse: "{path_str}"')
3536   Записывает в levels значение list(current) + [path_str]
3537 Иначе
3538   Записывает в levels значение list(current)
3541 Записывает в project значение SBCache().query_or_create_project(self.UPROJECT_PATH.get_value())
3542 Записывает в cmaps значение [Map(id=None, project=None, gamepath=map) for map in levels]
3543 Вызывает SBCache().update_project_maps(project=project, maps=cmaps)
3545 Возвращает levels
```

<a id="sym-2113063"></a>

## _find_levels

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3547 · function

```
None _find_levels(self, levels: list[str], stop_event: Optional[threading.Event] = None)
```

AST · строки 3547–3653

```
3548 Операция — '''
    Returns a list of full level paths in an Unreal Engine project and
    in plugins such as:
        [
            "/Game/Maps/MapName",
            "/MyPlugin/Levels/MapName"
        ]
    The slashes will always be "/" independent of the platform's separator. '''
3557 Записывает в project_maps_path значение os.path.normpath( os.path.join( self.get_project_content_dir(), self.MAPS_PATH.get_value()))
3566 Обновляет search_paths операцией : list[tuple[Optional[UnrealPlugin], Path]] = с [ (None, Path(project_maps_path)) ]
3570 Цикл — for unreal_content_plugin in self.get_unreal_content_plugins()
3571   Вызывает search_paths.append( (unreal_content_plugin, unreal_content_plugin.plugin_content_path))
3575 Вложенное определение — def get_umap_files(dirpath) -> list:
3605 Записывает в maps_filter значение self.MAPS_FILTER.get_value()
3607 Цикл — for (unreal_content_plugin, maps_path) in search_paths: # Stop the search if the user doesn't want to wait any longer.
3610   Если stop_event and stop_event.is_set()
3611     Выходит из ближайшего цикла или switch — break
3613   Защищённый блок — try
3614     Записывает в umaps значение get_umap_files(maps_path)
3615     Обработчик исключения — except FileNotFoundError: # This is normal for non-content plugins.
3617       Переходит к следующей итерации — continue
3619   Цикл — for umap in umaps
3620     Если not fnmatch.fnmatch(umap.name, maps_filter)
3621       Переходит к следующей итерации — continue
3623     Если mapgamepath := self.resolve_content_path(umap.path)
3624       Записывает в mapgamepath значение mapgamepath.with_suffix('')
3625       Если mapgamepath not in levels
3626         Вызывает levels.append(str(mapgamepath))
3627     Иначе
3628       Вызывает LOGGER.warning(f"No game path for {umap.path}")
3633 Записывает в project значение SBCache().query_or_create_project(self.UPROJECT_PATH.get_value())
3635 Если stop_event and stop_event.is_set()
3637   Вызывает LOGGER.info("Stopped level scan early, this will merge partial search results with the existing cache.")
3639   Записывает в existing_maps значение SBCache().query_maps(project)
3640   Записывает в existing_paths значение {map.gamepath for map in existing_maps}
3642   Записывает в merged_paths значение sorted(existing_paths.union(levels))
3643   Записывает в merged_maps значение [Map(id=None, project=None, gamepath=path) for path in merged_paths]
3646   Вызывает levels.clear()
3647   Вызывает levels.extend(merged_paths)
3649   Вызывает SBCache().update_project_maps(project=project, maps=merged_maps)
3650 Иначе
3651   Вызывает levels.sort()
3652   Записывает в cmaps значение [Map(id=None, project=None, gamepath=map) for map in levels]
3653   Вызывает SBCache().update_project_maps(project=project, maps=cmaps)
```

<a id="sym-2113064"></a>

## _find_levels::get_umap_files

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3575 · function

```
list _find_levels::get_umap_files(dirpath)
```

AST · строки 3575–3603

```
3576 Операция — ''' Returns a list with all *.map files in the recursively searched dirpath

    Pre-filtering by .umap extension is faster than fnmatch on all files
    Currently there are no use cases where a different extension is of interest.

    Parameters
    ----------
    dirpath: str
        Directory to be recursively searched for .umap files

    Returns
    -------
        list
            List of found map entries.
    '''
3591 Записывает в umap_files значение []
3593 Цикл — for entry in os.scandir(dirpath)
3595   Если stop_event and stop_event.is_set()
3596     Выходит из ближайшего цикла или switch — break
3598   Если entry.is_file() and entry.name.endswith(".umap")
3599     Вызывает umap_files.append(entry)
3600   Иначе, если entry.is_dir()
3601     Вызывает umap_files.extend(get_umap_files(entry.path))
3603 Возвращает umap_files
```

<a id="sym-2113065"></a>

## get_levels

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3655 · function

```
list[str] get_levels(self)
```

AST · строки 3655–3661

```
3656 Операция — ''' Returns a list with all *.map files from the cache '''
3657 Записывает в project значение SBCache().query_project(self.UPROJECT_PATH.get_value())
3658 Если project is None
3659   Возвращает []
3660 Записывает в maps значение SBCache().query_maps(project)
3661 Возвращает [map.gamepath for map in maps]
```

<a id="sym-2113066"></a>

## multiuser_server_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3663 · function

```
multiuser_server_path(self)
```

AST · строки 3663–3669

```
3664 Если self.MUSERVER_SLATE_MODE.get_value()
3665   Возвращает self.engine_exe_path( self.ENGINE_DIR.get_value(), self.MULTIUSER_SLATE_SERVER_EXE.get_value())
3667 Иначе
3668   Возвращает self.engine_exe_path( self.ENGINE_DIR.get_value(), self.MULTIUSER_SERVER_EXE.get_value())
```

<a id="sym-2113067"></a>

## multiuser_server_session_directory_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3671 · function

```
multiuser_server_session_directory_path(self)
```

AST · строки 3671–3678

```
3672 Если self.MUSERVER_WORKING_DIR.get_value()
3673   Возвращает self.MUSERVER_WORKING_DIR.get_value()
3675 Если self.MUSERVER_SLATE_MODE.get_value()
3676   Возвращает os.path.join(self.ENGINE_DIR.get_value(), "Programs", "UnrealMultiUserSlateServer", "Intermediate", "MultiUser")
3678 Возвращает os.path.join(self.ENGINE_DIR.get_value(), "Programs", "UnrealMultiUserServer", "Intermediate", "MultiUser")
```

<a id="sym-2113068"></a>

## multiuser_server_log_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3680 · function

```
multiuser_server_log_path(self)
```

AST · строки 3680–3684

```
3681 Если self.MUSERVER_SLATE_MODE.get_value()
3682   Возвращает os.path.join(self.ENGINE_DIR.get_value(), "Programs", "UnrealMultiUserSlateServer", "Saved", "Logs", "UnrealMultiUserSlateServer.log")
3684 Возвращает os.path.join(self.ENGINE_DIR.get_value(), "Programs", "UnrealMultiUserServer", "Saved", "Logs", "UnrealMultiUserServer.log")
```

<a id="sym-2113069"></a>

## listener_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3686 · function

```
listener_path(self)
```

AST · строки 3686–3688

```
3687 Возвращает self.engine_exe_path( self.ENGINE_DIR.get_value(), self.LISTENER_EXE.get_value())
```

<a id="sym-2113070"></a>

## sblhelper_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3690 · function

```
sblhelper_path(self)
```

AST · строки 3690–3692

```
3691 Возвращает self.engine_exe_path( self.ENGINE_DIR.get_value(), self.SBLHELPER_EXE.get_value())
```

<a id="sym-2113071"></a>

## unreal_device_addresses

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3695 · function

```
unreal_device_addresses(self)
```

AST · строки 3695–3703

```
3696 Записывает в unreal_addresses значение []
3697 Цикл — for (device_type, device_name), (settings, overrides) in \ self._device_settings.items()
3699   Если device_type == "Unreal"
3700     Цикл — for setting in settings
3701       Если setting.attr_name == "address"
3702         Вызывает unreal_addresses.append(setting.get_value(device_name))
3703 Возвращает unreal_addresses
```

<a id="sym-2113072"></a>

## engine_exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3706 · function

```
engine_exe_path(engine_dir: str, exe_basename: str)
```

AST · строки 3706–3740

```
3707 Операция — '''
    Returns platform-dependent path to the specified engine executable.
    '''
3710 Записывает в exe_name значение exe_basename
3711 Записывает в platform_bin_subdir значение ''
3713 Если sys.platform.startswith('win')
3714   Записывает в platform_bin_subdir значение 'Win64'
3715   Записывает в platform_bin_path значение os.path.normpath( os.path.join(engine_dir, 'Binaries', platform_bin_subdir))
3717   Записывает в given_path значение os.path.join(platform_bin_path, exe_basename)
3718   Если os.path.exists(given_path)
3719     Возвращает given_path
3722   Записывает в pathexts значение os.environ.get( 'PATHEXT', '.COM;.EXE;.BAT;.CMD').split(';')
3724   Цикл — for ext in pathexts
3725     Записывает в testpath значение os.path.join( platform_bin_path, f'{exe_basename}{ext}')
3727     Если os.path.isfile(testpath)
3728       Возвращает testpath
3731   Возвращает given_path
3732 Иначе
3733   Если sys.platform.startswith('linux')
3734     Записывает в platform_bin_subdir значение 'Linux'
3735   Иначе, если sys.platform.startswith('darwin')
3736     Записывает в platform_bin_subdir значение 'Mac'
3738   Возвращает os.path.normpath( os.path.join( engine_dir, 'Binaries', platform_bin_subdir, exe_name))
```

<a id="sym-2113073"></a>

## init

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3744 · function

```
init(self)
```

AST · строки 3744–3806

```
3745 Записывает в user_settings_path значение CONFIG_MGR.user_settings_file_path
3747 Защищённый блок — try
3748   В контексте — with open(user_settings_path, encoding='utf-8') as f
3749     Вызывает LOGGER.debug(f'Loading Settings {user_settings_path}')
3750     Записывает в data значение json.load(f)
3751   Обработчик исключения — except FileNotFoundError: # Create a default user_settings
3753     Вызывает LOGGER.debug('Creating default user settings')
3754     Записывает в data значение {}
3755   Обработчик исключения — except ValueError
3756     Вызывает LOGGER.error(f'{user_settings_path} has invalid JSON format. ')
3758     Записывает в backup_path значение CONFIG_MGR.user_settings_backup_file_path
3760     Записывает в answer значение QtWidgets.QMessageBox.question( None, 'Invalid User Settings', 'User settings has invalid JSON format and will be replaced with a valid a new default JSON.\n\n' f'Do you want to save a backup named {ConfigManager.USER_SETTINGS_BACKUP_FILE_NAME} (overwrites existing)?', QtWidgets.QMessageBox.Yes | QtWidgets.QMessageBox.No )
3767     Если answer == QtWidgets.QMessageBox.Yes
3768       Если os.path.exists(backup_path)
3769         Вызывает os.remove(backup_path)
3770       Вызывает shutil.copy(user_settings_path, backup_path)
3772     Записывает в data значение {}
3774 Записывает в self.CONFIG значение data.get('config')
3775 Если self.CONFIG
3776   Защищённый блок — try
3777     Записывает в self.CONFIG значение CONFIG_MGR.get_absolute_config_path(self.CONFIG)
3778     Обработчик исключения — except ConfigPathError as e
3779       Вызывает LOGGER.error(e)
3780       Записывает в self.CONFIG значение None
3782 Если not self.CONFIG
3783   Записывает в config_paths значение CONFIG_MGR.list_config_paths()
3784   Записывает в self.CONFIG значение config_paths[0] if config_paths else None
3787 Записывает в self.ADDRESS значение LocalAddressSetting( "address", "Address", data.get("address", socket.gethostbyname(socket.gethostname())) )
3792 Записывает в self.TRANSPORT_PATH значение FilePathSetting( "transport_path", "Transport path", data.get('transport_path', '') )
3799 Записывает в self.CURRENT_SEQUENCE значение data.get('current_sequence', 'Default')
3800 Записывает в self.CURRENT_SLATE значение data.get('current_slate', 'Scene')
3801 Записывает в self.CURRENT_TAKE значение data.get('current_take', 1)
3802 Записывает в self.CURRENT_LEVEL значение data.get('current_level', None)
3803 Записывает в self.LAST_BROWSED_PATH значение data.get('last_browsed_path', None)
3806 Вызывает self.save()
```

<a id="sym-2113074"></a>

## save

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 3808 · function

```
save(self)
```

AST · строки 3808–3835

```
3812 Вызывает self.ADDRESS.check_and_fix_bad_ip()
3814 Записывает в data значение { 'config': '', 'address': self.ADDRESS.get_value(), 'transport_path': self.TRANSPORT_PATH.get_value(), 'current_sequence': self.CURRENT_SEQUENCE, 'current_slate': self.CURRENT_SLATE, 'current_take': self.CURRENT_TAKE, 'current_level': self.CURRENT_LEVEL, 'last_browsed_path': self.LAST_BROWSED_PATH, }
3825 Если self.CONFIG
3826   Защищённый блок — try
3827     Записывает в data['config'] значение str(CONFIG_MGR.get_relative_config_path(self.CONFIG))
3828     Обработчик исключения — except ConfigPathError as e
3829       Вызывает LOGGER.error(e)
3830     Обработчик исключения — except ValueError as e
3831       Записывает в data['config'] значение str(self.CONFIG)
3833 Вызывает CONFIG_MGR.user_settings_file_path.parent.mkdir(parents=True, exist_ok=True)
3834 В контексте — with open(CONFIG_MGR.user_settings_file_path, 'w', encoding='utf-8') as f
3835   Вызывает json.dump(data, f, indent=4)
```

<a id="sym-2113075"></a>

## encrypted_at_rest

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 24 · function

```
bool encrypted_at_rest(cls)
```

AST · строки 24–25

```
25 Возвращает False
```

<a id="sym-2113076"></a>

## get

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 28 · function

```
Optional[Credential] get( self, key: str )
```

AST · строки 28–32

```
32 Операция — pass
```

<a id="sym-2113077"></a>

## set

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 35 · function

```
None set( self, key: str, val: Optional[Credential] )
```

AST · строки 35–40

```
40 Операция — pass
```

<a id="sym-2113078"></a>

## create

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 43 · function

```
CredentialStore create()
```

AST · строки 43–49

```
44 Если sys.platform.startswith('win')
45   Возвращает CredentialStoreWindows()
46 Иначе, если os.name == 'posix'
47   Возвращает CredentialStorePosix()
49 Возвращает CredentialStoreGeneric()
```

<a id="sym-2113079"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 53 · function

```
__init__(self)
```

AST · строки 53–56

```
54 Вызывает super().__init__()
56 Обновляет self._tempstore операцией : dict[str, CredentialStore.Credential] = с {}
```

<a id="sym-2113080"></a>

## get

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 58 · function

```
Optional[CredentialStore.Credential] get( self, key: str )
```

AST · строки 58–62

```
62 Возвращает self._tempstore.get(key)
```

<a id="sym-2113081"></a>

## set

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 64 · function

```
None set( self, key: str, val: Optional[CredentialStore.Credential] )
```

AST · строки 64–72

```
69 Если val
70   Записывает в self._tempstore[key] значение val
71 Иначе, если key in self._tempstore
72   Вызывает self._tempstore.pop(key)
```

<a id="sym-2113082"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 80 · function

```
__init__(self)
```

AST · строки 80–83

```
81 Вызывает super().__init__()
83 Операция — del self._tempstore
```

<a id="sym-2113083"></a>

## _credential_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 86 · function

```
pathlib.Path _credential_dir(cls)
```

AST · строки 86–87

```
87 Возвращает pathlib.Path(pathlib.Path.home(), '.switchboard')
```

<a id="sym-2113084"></a>

## _credential_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 90 · function

```
pathlib.Path _credential_path(cls, key: str)
```

AST · строки 90–91

```
91 Возвращает pathlib.Path(cls._credential_dir(), f'credential_{key}.json')
```

<a id="sym-2113085"></a>

## get

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 93 · function

```
Optional[CredentialStore.Credential] get(self, key: str)
```

AST · строки 93–115

```
94 Записывает в path значение self._credential_path(key)
95 Если not path or not path.is_file()
96   Возвращает None
98 Записывает в stat значение os.lstat(path)
99 Записывает в current_uid значение os.getuid()
100 Если stat.st_uid != current_uid
101   Вызывает logging.error( f'Credential file {path} is not owned by the current user!')
104 Записывает в share_flags значение stat.st_mode & self.PERMISSION_MASK
105 Если share_flags != self.CRED_FILE_FLAGS
106   Вызывает logging.error( f'Credential file {path} has incorrect permissions!')
109 В контексте — with path.open() as f
110   Записывает в cred значение json.load(f)
111   Если ('user' in cred) and ('blob' in cred)
112     Возвращает CredentialStore.Credential(cred['user'], cred['blob'])
113   Иначе
114     Вызывает logging.error(f'Error parsing credential: {cred}')
115     Возвращает None
```

<a id="sym-2113086"></a>

## set

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 117 · function

```
None set(self, key: str, val: Optional[CredentialStore.Credential])
```

AST · строки 117–129

```
118 Записывает в cred_path значение self._credential_path(key)
119 Если val is None
120   Вызывает cred_path.unlink()
121   Завершает вызов без значения
123 Записывает в cred_dir значение cred_path.parent
124 Вызывает cred_dir.mkdir(mode=0o700, parents=True, exist_ok=True)
126 Записывает в (tmp_fd, tmp_path) значение tempfile.mkstemp(dir=cred_dir, text=True)
127 В контексте — with os.fdopen(tmp_fd, mode='w') as f
128   Вызывает f.write(json.dumps({'user': val.username, 'blob': val.blob}))
129 Вызывает os.replace(tmp_path, cred_path)
```

<a id="sym-2113087"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 141 · function

```
__init__(self)
```

AST · строки 141–143

```
142 Вызывает super().__init__()
143 Операция — del self._tempstore
```

<a id="sym-2113088"></a>

## encrypted_at_rest

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 146 · function

```
bool encrypted_at_rest(cls)
```

AST · строки 146–147

```
147 Возвращает True
```

<a id="sym-2113089"></a>

## get

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 149 · function

```
Optional[CredentialStore.Credential] get(self, key: str)
```

AST · строки 149–175

```
150 Записывает в need_credfree значение False
151 Записывает в cred значение ctypes.pointer(CREDENTIALW())
152 Защищённый блок — try
153   Вызывает CredReadW( TargetName=f'Switchboard_{key}', Type=CRED_TYPE_GENERIC, Flags=0, Credential=ctypes.byref(cred) )
160   Записывает в need_credfree значение True
162   Записывает в username значение cred.contents.UserName
163   Записывает в blob_bytes значение cred.contents.CredentialBlob
164   Записывает в blob_len значение cred.contents.CredentialBlobSize
165   Записывает в blob_codepoints значение [ int.from_bytes(blob_bytes[idx:idx+2], 'little') for idx in range(0, blob_len, 2)]
168   Записывает в blob_str значение ''.join(map(chr, blob_codepoints))
170   Возвращает CredentialStore.Credential(username, blob_str)
171   Обработчик исключения — except KeyError
172     Возвращает None
173 finally
174   Если need_credfree
175     Вызывает CredFree(cred)
```

<a id="sym-2113090"></a>

## set

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/credential_store.py, строка 177 · function

```
None set( self, key: str, val: Optional[CredentialStore.Credential] )
```

AST · строки 177–202

```
182 Записывает в target_name значение f'Switchboard_{key}'
183 Если not val
184   Вызывает CredDeleteW(target_name, CRED_TYPE_GENERIC)
185   Завершает вызов без значения
187 Записывает в cred значение CREDENTIALW()
188 Записывает в cred.Type значение CRED_TYPE_GENERIC
189 Записывает в cred.Persist значение CRED_PERSIST_LOCAL_MACHINE
190 Записывает в cred.TargetName значение target_name
191 Записывает в cred.UserName значение val.username
193 Записывает в blob_bytearr значение bytearray()
194 Цикл — for codepoint in val.blob
195   Вызывает blob_bytearr.extend(int.to_bytes(ord(codepoint), 2, 'little'))
197 Записывает в blob_byte_len значение len(blob_bytearr)
198 Записывает в cred.CredentialBlobSize значение blob_byte_len
199 Записывает в cred.CredentialBlob значение ((ctypes.wintypes.BYTE * blob_byte_len) .from_buffer(blob_bytearr))
202 Вызывает CredWriteW(ctypes.byref(cred), 0)
```

<a id="sym-2113091"></a>

## test

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/debug_utils.py, строка 16 · function

```
test()
```

AST · строки 16–18

```
17 Операция — ''' Placeholder for debugging tests. Will be called from Tools Menu item. '''
18 Операция — pass
```

<a id="sym-2113092"></a>

## register_menu_actions

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/debug_utils.py, строка 21 · function

```
None register_menu_actions(menu: QMenu)
```

AST · строки 21–33

```
22 Операция — '''
    Registers menu actions to the given QMenu object.

    This function adds a new action labeled "Test" to the provided QMenu. 
    When the action is triggered, the `test()` function is called.

    Args:
        menu (QMenu): The QMenu object to which the action should be added.
    '''
32 Записывает в action значение register_menu_action(menu, "&Test")
33 Вызывает action.triggered.connect(lambda: test())
```

<a id="sym-2113093"></a>

## register_menu_action

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/debug_utils.py, строка 36 · function

```
QWidgetAction register_menu_action( current_menu: QMenu, actionname: str, menunames: List[str] = [], actiontooltip: str = '')
```

AST · строки 36–83

```
41 Операция — ''' Registers a QWidgetAction with the tools menu

    Args:
        current_menu: Current menu we're adding to. actionname: Name of the action to be added menunames: Submenu(s) where to place the given action Returns: QWidgetAction: The action that was created. '''
55 Цикл — for menuname in menunames
57   Записывает в create_menu значение True
60   Цикл — for current_action in current_menu.actions()
62     Записывает в submenu значение current_action.menu()
64     Если submenu and (menuname == submenu.title())
65       Записывает в current_menu значение submenu
66       Записывает в create_menu значение False
67       Выходит из ближайшего цикла или switch — break
70   Если create_menu
71     Записывает в newmenu значение QMenu(parent=current_menu)
72     Вызывает newmenu.setTitle(menuname)
73     Вызывает current_menu.addMenu(newmenu)
74     Записывает в current_menu значение newmenu
77 Записывает в action значение QWidgetAction(current_menu)
78 Вызывает action.setText(actionname)
79 Вызывает action.setToolTip(actiontooltip)
80 Вызывает current_menu.setToolTipsVisible(True)
81 Вызывает current_menu.addAction(action)
83 Возвращает action
```

<a id="sym-2113094"></a>

## print_instances

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/debug_utils.py, строка 86 · function

```
None print_instances(cls: type, print_func: Callable[[object], str])
```

AST · строки 86–104

```
87 Операция — ''' Prints the number of instances and the identifying information of all instances of the given class,
    using the provided print_func for displaying identifying information. Useful when tracking down memory leaks.

    Example:
        print_instances(BoolSetting, lambda setting: setting.nice_name)

    Args:
        cls: The class type for which to print instances.
        print_func: A function that takes an object of type `cls` and returns a string for identifying it.
    '''
97 Записывает в instances значение [obj for obj in gc.get_objects() if isinstance(obj, cls)]
100 Вызывает LOGGER.debug(f"{cls.__name__}: {len(instances)} instances")
103 Цикл — for instance in sorted(instances, key=print_func)
104   Вызывает LOGGER.debug(f"{cls.__name__} instance: {print_func(instance)}")
```

<a id="sym-2113095"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 19 · function

```
__init__(self, name, parent=None)
```

AST · строки 19–32

```
20 Вызывает super().__init__(parent)
22 Вызывает self.setEditTriggers(QtWidgets.QAbstractItemView.NoEditTriggers)
23 Вызывает self.setFocusPolicy(QtCore.Qt.NoFocus)
25 Вызывает self.setSelectionMode(QtWidgets.QAbstractItemView.MultiSelection)
27 Обновляет self._devices операцией : Dict[int, Device] = с {}
29 Записывает в self._header_by_category_name значение {}
31 Записывает в self._autojoin_device_guard значение False
32 Вызывает self.setMinimumSize(self.minimumSize().width(), 5)
```

<a id="sym-2113096"></a>

## mousePressEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 35 · function

```
mousePressEvent(self, e)
```

AST · строки 35–36

```
36 Операция — pass
```

<a id="sym-2113097"></a>

## mouseReleaseEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 38 · function

```
mouseReleaseEvent(self, e)
```

AST · строки 38–39

```
39 Операция — pass
```

<a id="sym-2113098"></a>

## mouseDoubleClickEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 41 · function

```
mouseDoubleClickEvent(self, e)
```

AST · строки 41–42

```
42 Операция — pass
```

<a id="sym-2113099"></a>

## mouseMoveEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 44 · function

```
mouseMoveEvent(self, e)
```

AST · строки 44–45

```
45 Операция — pass
```

<a id="sym-2113100"></a>

## contextMenuEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 47 · function

```
contextMenuEvent(self, event)
```

AST · строки 47–67

```
49 Записывает в item значение self.itemAt(event.pos())
51 Если not item
52   Завершает вызов без значения
54 Записывает в item_widget значение self.itemWidget(item)
55 Операция — assert item_widget
58 Если isinstance(item_widget, DeviceWidgetHeader)
59   Завершает вызов без значения
61 Записывает в device_context_menu значение QtWidgets.QMenu(self)
63 Вызывает device_context_menu.addAction("Remove device", lambda: self.ask_to_confirm_device_removal(event.pos()))
64 Вызывает item_widget.populate_context_menu(device_context_menu)
66 Вызывает device_context_menu.exec_(event.globalPos())
67 Вызывает event.accept()
```

<a id="sym-2113101"></a>

## ask_to_confirm_device_removal

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 69 · function

```
ask_to_confirm_device_removal(self, pos)
```

AST · строки 69–75

```
70 Записывает в item значение self.itemAt(pos)
71 Записывает в item_widget значение self.itemWidget(item)
73 Записывает в confirmation значение QtWidgets.QMessageBox.question(self, "Device Removal Confirmation", "Are you sure you want to delete this device?")
74 Если confirmation == QtWidgets.QMessageBox.Yes
75   Вызывает self.signal_remove_device.emit(item_widget.device_hash)
```

<a id="sym-2113102"></a>

## devices_in_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 77 · function

```
devices_in_category(self, category)
```

AST · строки 77–89

```
78 Если category not in self._header_by_category_name
79   Возвращает []
81 Записывает в header_item значение self._header_by_category_name[category]
82 Записывает в header_row значение self.row(header_item)
83 Записывает в device_widgets значение []
84 Цикл — for row in range(header_row+1, self.count())
85   Записывает в widget значение self.itemWidget(self.item(row))
86   Если type(widget) == DeviceWidgetHeader
87     Выходит из ближайшего цикла или switch — break
88   Вызывает device_widgets.append(widget)
89 Возвращает device_widgets
```

<a id="sym-2113103"></a>

## on_device_removed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 91 · function

```
on_device_removed(self, device_hash, device_type, *args)
```

AST · строки 91–108

```
92 Вызывает self._devices.pop(device_hash)
94 Цикл — for i in range(self.count())
95   Записывает в item значение self.item(i)
96   Записывает в widget значение self.itemWidget(item)
97   Если widget.device_hash == device_hash
98     Вызывает self.takeItem(self.row(item))
99     Выходит из ближайшего цикла или switch — break
101 Записывает в category значение device_type
102 Записывает в remaining_devices_in_category значение self.devices_in_category(category)
103 Если len(remaining_devices_in_category) == 0
104   Записывает в header_item значение self._header_by_category_name[category]
105   Вызывает self.takeItem(self.row(header_item))
106   Вызывает self._header_by_category_name.pop(category)
108 Вызывает self.update_header_autojoin_state(category)
```

<a id="sym-2113104"></a>

## on_connect_all_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 110 · function

```
on_connect_all_toggled(self, plugin_name, state)
```

AST · строки 110–111

```
111 Вызывает self.signal_connect_all_plugin_devices_toggled.emit(plugin_name, state)
```

<a id="sym-2113105"></a>

## on_open_all_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 113 · function

```
on_open_all_toggled(self, plugin_name, state)
```

AST · строки 113–114

```
114 Вызывает self.signal_connect_all_plugin_devices_toggled.emit(plugin_name, state)
```

<a id="sym-2113106"></a>

## add_header

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 116 · function

```
add_header(self, label_name, show_open_button, show_connect_button, show_changelist, show_autojoin)
```

AST · строки 116–128

```
117 Записывает в header_widget значение DeviceWidgetHeader(label_name, show_open_button, show_connect_button, show_changelist, show_autojoin)
118 Вызывает header_widget.signal_connect_all_toggled.connect(self.signal_connect_all_plugin_devices_toggled)
119 Вызывает header_widget.signal_open_all_toggled.connect(self.signal_open_all_plugin_devices_toggled)
121 Записывает в device_item значение QtWidgets.QListWidgetItem()
122 Записывает в header_item_size значение QtCore.QSize(header_widget.sizeHint().width(), sb_widgets.DEVICE_HEADER_LIST_WIDGET_HEIGHT)
123 Вызывает device_item.setSizeHint(header_item_size)
124 Вызывает self.addItem(device_item)
125 Вызывает self.setItemWidget(device_item, header_widget)
127 Вызывает self.attach_autojoin_button(header_widget, label_name)
128 Возвращает device_item
```

<a id="sym-2113107"></a>

## update_header_autojoin_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 130 · function

```
update_header_autojoin_state(self, category)
```

AST · строки 130–151

```
131 Если self._autojoin_device_guard
132   Завершает вызов без значения
134 Записывает в header_item значение self._header_by_category_name.get(category)
135 Если not header_item
136   Завершает вызов без значения
138 Записывает в header_widget значение self.itemWidget(header_item)
139 Операция — assert isinstance(header_widget, DeviceWidgetHeader)
141 Если header_widget.autojoin_mu is None
142   Завершает вызов без значения
144 Записывает в any_set значение False
145 Цикл — for device in self.devices()
146   Записывает в is_autojoin_set значение device.autojoin_mu_server and device.autojoin_mu_server.get_value()
147   Записывает в any_set значение any_set or is_autojoin_set
149 Записывает в wasBlockingSignals значение header_widget.autojoin_mu.get_button().blockSignals(True)
150 Вызывает header_widget.autojoin_mu.get_button().setChecked(any_set)
151 Вызывает header_widget.autojoin_mu.get_button().blockSignals(wasBlockingSignals)
```

<a id="sym-2113108"></a>

## connect_to_device_autojoin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 153 · function

```
connect_to_device_autojoin(self, device, category)
```

AST · строки 153–164

```
154 Операция — ''' Connects to the device autojoin setting with a weak reference to avoid strong reference cycles. '''
155 Записывает в self_weak_ref значение weakref.ref(self)
157 Вложенное определение — def child_device_changed_weak():
162 Если device.autojoin_mu_server
163   Вызывает device.autojoin_mu_server.signal_setting_changed.connect(child_device_changed_weak)
164   Вызывает self.update_header_autojoin_state(category)
```

<a id="sym-2113109"></a>

## connect_to_device_autojoin::child_device_changed_weak

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 157 · function

```
connect_to_device_autojoin::child_device_changed_weak()
```

AST · строки 157–160

```
158 Записывает в self_instance значение self_weak_ref()
159 Если self_instance is not None
160   Вызывает self_instance.update_header_autojoin_state(category)
```

<a id="sym-2113110"></a>

## attach_autojoin_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 166 · function

```
attach_autojoin_button(self, header_widget, category)
```

AST · строки 166–174

```
167 Если header_widget.autojoin_mu is None
168   Завершает вызов без значения
169 Записывает в autojoin значение header_widget.autojoin_mu
171 Вложенное определение — def do_set_autojoin():
174 Вызывает autojoin.signal_device_widget_autojoin_mu.connect(do_set_autojoin)
```

<a id="sym-2113111"></a>

## attach_autojoin_button::do_set_autojoin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 171 · function

```
attach_autojoin_button::do_set_autojoin()
```

AST · строки 171–172

```
172 Вызывает self.set_autojoin_mu(autojoin, category)
```

<a id="sym-2113112"></a>

## set_autojoin_mu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 176 · function

```
set_autojoin_mu(self, autojoin_ui, category)
```

AST · строки 176–183

```
177 Записывает в self._autojoin_device_guard значение True
179 Записывает в is_checked значение autojoin_ui.is_autojoin_enabled()
180 Цикл — for device in self.devices_in_category(category)
181   Вызывает device.autojoin_mu.set_autojoin_mu(is_checked)
183 Записывает в self._autojoin_device_guard значение False
```

<a id="sym-2113113"></a>

## add_device_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 185 · function

```
add_device_widget(self, device: Device)
```

AST · строки 185–213

```
186 Записывает в category значение device.category_name
187 Если category not in self._header_by_category_name.keys()
188   Записывает в header_widget_config значение device.plugin_header_widget_config()
189   Записывает в show_open_button значение PluginHeaderWidgets.OPEN_BUTTON in header_widget_config
190   Записывает в show_connect_button значение PluginHeaderWidgets.CONNECT_BUTTON in header_widget_config
191   Записывает в show_changelist значение PluginHeaderWidgets.CHANGELIST_LABEL in header_widget_config
192   Записывает в show_autojoin значение PluginHeaderWidgets.AUTOJOIN_MU in header_widget_config
193   Записывает в self._header_by_category_name[category] значение self.add_header(category, show_open_button, show_connect_button, show_changelist, show_autojoin)
195 Записывает в header_item значение self._header_by_category_name[category]
196 Записывает в header_row значение self.row(header_item)
198 Записывает в device_item значение QtWidgets.QListWidgetItem()
199 Записывает в device_item_size значение QtCore.QSize(device.widget.sizeHint().width(), sb_widgets.DEVICE_LIST_WIDGET_HEIGHT)
200 Вызывает device_item.setSizeHint(device_item_size)
201 Вызывает self.insertItem(header_row+1, device_item)
202 Вызывает self.setItemWidget(device_item, device.widget)
205 Записывает в self._devices[device.device_hash] значение device
207 Вызывает self.signal_register_device_widget.emit(device.widget)
209 Вызывает device.widget.update_status(device.status, device.status, device)
211 Вызывает self.connect_to_device_autojoin(device, category)
213 Возвращает device.widget
```

<a id="sym-2113114"></a>

## clear_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 215 · function

```
clear_widgets(self)
```

AST · строки 215–218

```
216 Вызывает self.clear()
217 Записывает в self._devices значение {}
218 Записывает в self._header_by_category_name значение {}
```

<a id="sym-2113115"></a>

## widget_item_by_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 220 · function

```
widget_item_by_device(self, device: Device)
```

AST · строки 220–230

```
221 Цикл — for i in range(self.count())
222   Записывает в item значение self.item(i)
223   Записывает в widget значение self.itemWidget(item)
225   Если not widget
226     Переходит к следующей итерации — continue
228   Если widget.device_hash == device.device_hash
229     Возвращает item
230 Возвращает None
```

<a id="sym-2113116"></a>

## device_widget_by_hash

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 232 · function

```
device_widget_by_hash(self, device_hash: int)
```

AST · строки 232–236

```
233 Если device_hash not in self._devices
234   Возвращает None
236 Возвращает self._devices[device_hash].widget
```

<a id="sym-2113117"></a>

## devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 238 · function

```
devices(self)
```

AST · строки 238–239

```
239 Возвращает self._devices.values()
```

<a id="sym-2113118"></a>

## device_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 241 · function

```
device_widgets(self)
```

AST · строки 241–243

```
242 Записывает в widgets значение [device.widget for device in self._devices.values()]
243 Возвращает widgets
```

<a id="sym-2113119"></a>

## update_category_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 245 · function

```
update_category_status( self, category_name: str, devices: List[Device])
```

AST · строки 245–295

```
249 Записывает в header_item значение self._header_by_category_name.get(category_name)
250 Если not header_item
253   Завершает вызов без значения
255 Записывает в header_widget значение self.itemWidget(header_item)
256 Операция — assert isinstance(header_widget, DeviceWidgetHeader)
258 Вложенное определение — def device_control_buttons(button_name):
264 Защищённый блок — try: # New logic: base directly on devices' button states.
266   Записывает в connect_checked значение any( b.isChecked() for b in device_control_buttons('connect'))
269   Записывает в connect_enabled значение any( b.isEnabled() and (b.isChecked() == connect_checked) for b in device_control_buttons('connect'))
273   Записывает в open_checked значение any( b.isChecked() for b in device_control_buttons('open'))
276   Записывает в open_enabled значение any( b.isEnabled() and (b.isChecked() == open_checked) for b in device_control_buttons('open'))
280   Вызывает header_widget.update_connect_state(checked=connect_checked, enabled=connect_enabled)
282   Вызывает header_widget.update_open_state(checked=open_checked, enabled=open_enabled)
284   Обработчик исключения — except KeyError: # Couldn't index expected control_buttons; use old logic.
286     Записывает в any_connected значение False
287     Записывает в any_opened значение False
288     Цикл — for device in devices
289       Обновляет any_connected операцией |= с (not device.is_disconnected)
290       Обновляет any_opened операцией |= с (device.status > DeviceStatus.CLOSED)
292     Вызывает header_widget.update_connect_state(checked=any_connected, enabled=True)
294     Вызывает header_widget.update_open_state(checked=any_opened, enabled=any_connected)
```

<a id="sym-2113120"></a>

## update_category_status::device_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 258 · function

```
update_category_status::device_control_buttons(button_name)
```

AST · строки 258–262

```
259 Цикл — for device in devices
260   Записывает в widget значение self.device_widget_by_hash(device.device_hash)
261   Если widget
262     Передаёт управление итератору — yield widget.control_buttons[button_name]
```

<a id="sym-2113121"></a>

## get_connect_and_open_all_button_states

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 297 · function

```
get_connect_and_open_all_button_states(self)
```

AST · строки 297–324

```
299 Вложенное определение — def category_header_widgets():
308 Записывает в connect_checked значение any( (w.connect_button and w.connect_button.isChecked()) for w in category_header_widgets())
311 Записывает в connect_enabled значение any( (w.connect_button and w.connect_button.isEnabled() and (w.connect_button.isChecked() == connect_checked)) for w in category_header_widgets())
316 Записывает в open_checked значение any( (w.open_button and w.open_button.isChecked()) for w in category_header_widgets())
319 Записывает в open_enabled значение any( (w.open_button and w.open_button.isEnabled() and (w.open_button.isChecked() == open_checked)) for w in category_header_widgets())
324 Возвращает connect_checked, connect_enabled, open_checked, open_enabled
```

<a id="sym-2113122"></a>

## get_connect_and_open_all_button_states::category_header_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 299 · function

```
get_connect_and_open_all_button_states::category_header_widgets()
```

AST · строки 299–306

```
300 Цикл — for category, header_item in self._header_by_category_name.items()
301   Если not header_item
302     Переходит к следующей итерации — continue
304   Записывает в header_widget значение self.itemWidget(header_item)
305   Операция — assert isinstance(header_widget, DeviceWidgetHeader)
306   Передаёт управление итератору — yield header_widget
```

<a id="sym-2113123"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 332 · function

```
__init__(self, name, show_open_button, show_connect_button, show_changelist, show_autojoin, parent=None)
```

AST · строки 332–396

```
333 Вызывает super().__init__(parent)
335 Записывает в self.name значение name
336 Записывает в self.address_label значение None
337 Записывает в self.device_hash значение 0
339 Записывает в self.layout значение QtWidgets.QHBoxLayout()
340 Вызывает self.layout.setContentsMargins(0, 6, 17, 6)
341 Вызывает self.setLayout(self.layout)
343 Вложенное определение — def __label(label_text):
349 Записывает в self.name_label значение __label(self.name + " Devices")
350 Записывает в self.address_label значение __label('Address')
351 Записывает в self.changelist_label значение __label('Changelist') if show_changelist else None
352 Вызывает self.layout.addWidget(self.name_label)
353 Вызывает self.layout.addWidget(self.address_label)
355 Записывает в spacer значение QtWidgets.QSpacerItem(0, 20, QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Minimum)
356 Вызывает self.layout.addItem(spacer)
358 Если self.changelist_label
359   Вызывает self.layout.addWidget(self.changelist_label)
360   Записывает в spacer значение QtWidgets.QSpacerItem(0, 20, QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Minimum)
361   Вызывает self.layout.addItem(spacer)
363 Записывает в self.autojoin_mu значение None
364 Если show_autojoin
365   Записывает в self.autojoin_mu значение DeviceAutoJoinMUServerUI("")
366   Записывает в self.autojoin_mu_button значение self.autojoin_mu.make_button(self)
367   Вызывает self.autojoin_mu_button.setStyleSheet("padding-right: -6px;")
368   Вызывает self.layout.addWidget(self.autojoin_mu_button)
370 Записывает в self.open_button значение None
371 Если show_open_button
372   Записывает в self.open_button значение sb_widgets.ControlQPushButton.create( icon_size=QtCore.QSize(21, 21), tool_tip=f'Start all connected {self.name} devices', hover_focus=False, name='open')
378   Вызывает self.layout.setAlignment(self.open_button, QtCore.Qt.AlignVCenter)
379   Вызывает self.open_button.clicked.connect(self.on_open_button_clicked)
380   Вызывает self.open_button.setEnabled(False)
381   Вызывает self.layout.addWidget(self.open_button)
383 Записывает в self.connect_button значение None
384 Если show_connect_button
385   Записывает в self.connect_button значение sb_widgets.ControlQPushButton.create( icon_size=QtCore.QSize(21, 21), tool_tip=f'Connect all {self.name} devices', hover_focus=False, name='connect')
391   Вызывает self.layout.setAlignment(self.connect_button, QtCore.Qt.AlignVCenter)
392   Вызывает self.connect_button.clicked.connect(self.on_connect_button_clicked)
393   Вызывает self.layout.addWidget(self.connect_button)
395 Вызывает self.name_label.setMinimumSize(QtCore.QSize(235, 0))
396 Вызывает self.address_label.setMinimumSize(QtCore.QSize(100, 0))
```

<a id="sym-2113124"></a>

## __init__::__label

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 343 · function

```
__init__::__label(label_text)
```

AST · строки 343–347

```
344 Записывает в label значение QtWidgets.QLabel()
345 Вызывает label.setText(label_text)
346 Вызывает label.setObjectName('widget_header')
347 Возвращает label
```

<a id="sym-2113125"></a>

## showEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 398 · function

```
showEvent(self, event)
```

AST · строки 398–401

```
399 Вызывает super().showEvent(event)
401 Вызывает self.find_address_label()
```

<a id="sym-2113126"></a>

## find_address_label

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 403 · function

```
find_address_label(self)
```

AST · строки 403–408

```
404 Записывает в labels значение self.findChildren(QtWidgets.QLabel)
405 Цикл — for label in labels
406   Если label.text() == 'Address'
407     Записывает в self.address_label значение label
408     Завершает вызов без значения
```

<a id="sym-2113127"></a>

## resizeEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 410 · function

```
resizeEvent(self, event)
```

AST · строки 410–421

```
411 Вызывает super().resizeEvent(event)
413 Если not self.address_label
414   Завершает вызов без значения
416 Записывает в width значение event.size().width()
418 Если width < sb_widgets.DEVICE_WIDGET_HIDE_ADDRESS_WIDTH
419   Вызывает self.address_label.hide()
420 Иначе
421   Вызывает self.address_label.show()
```

<a id="sym-2113128"></a>

## paintEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 423 · function

```
paintEvent(self, event)
```

AST · строки 423–427

```
424 Записывает в opt значение QtWidgets.QStyleOption()
425 Вызывает opt.initFrom(self)
426 Записывает в painter значение QtGui.QPainter(self)
427 Вызывает self.style().drawPrimitive(QtWidgets.QStyle.PE_Widget, opt, painter, self)
```

<a id="sym-2113129"></a>

## on_open_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 429 · function

```
on_open_button_clicked(self, checked)
```

AST · строки 429–432

```
430 Записывает в button_state значение checked
431 Записывает в plugin_name значение self.name
432 Вызывает self.signal_open_all_toggled.emit(plugin_name, button_state)
```

<a id="sym-2113130"></a>

## on_connect_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 434 · function

```
on_connect_button_clicked(self, checked)
```

AST · строки 434–437

```
435 Записывает в button_state значение checked
436 Записывает в plugin_name значение self.name
437 Вызывает self.signal_connect_all_toggled.emit(plugin_name, button_state)
```

<a id="sym-2113131"></a>

## update_connect_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 439 · function

```
update_connect_state(self, checked, enabled)
```

AST · строки 439–447

```
440 Если self.connect_button is None
441   Завершает вызов без значения
442 Вызывает self.connect_button.setEnabled(enabled)
443 Вызывает self.connect_button.setChecked(checked)
444 Если checked
445   Вызывает self.connect_button.setToolTip(f"Disconnect all connected {self.name} devices")
446 Иначе
447   Вызывает self.connect_button.setToolTip(f"Connect all {self.name} devices")
```

<a id="sym-2113132"></a>

## update_open_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/device_list_widget.py, строка 449 · function

```
update_open_state(self, checked, enabled)
```

AST · строки 449–457

```
450 Если self.open_button is None
451   Завершает вызов без значения
452 Вызывает self.open_button.setEnabled(enabled)
453 Вызывает self.open_button.setChecked(checked)
454 Если checked
455   Вызывает self.open_button.setToolTip(f"Stop all running {self.name} devices")
456 Иначе
457   Вызывает self.open_button.setToolTip(f"Start all connected {self.name} devices")
```

<a id="sym-2113133"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 89 · function

```
__init__(self, name: str, address: str, **kwargs)
```

AST · строки 89–127

```
90 Вызывает super().__init__()
92 Записывает в self._name значение name
93 Записывает в self.device_qt_handler значение DeviceQtHandler()
94 Записывает в self.autojoin_mu_server значение False
95 Записывает в self.setting_address значение AddressSetting('address', 'Address', address, category="Network Settings")
97 Записывает в weak_self значение weakref.ref(self)
98 Вызывает self.setting_address.signal_setting_changed.connect( lambda: weak_self() and weak_self()._check_recreate_osc_client())
102 Цикл — for setting in self.setting_overrides()
103   Если setting.attr_name in kwargs.keys()
104     Записывает в override значение kwargs[setting.attr_name]
105     Вызывает setting.override_value_from_config(self.name, override)
107 Обновляет self._project_changelist операцией : Optional[int | str] = с None
108 Обновляет self._engine_changelist операцией : Optional[int | str] = с None
110 Записывает в self._status значение DeviceStatus.DISCONNECTED
113 Записывает в self.auto_connect значение True
117 Записывает в self.device_hash значение random.getrandbits(64)
120 Обновляет self.osc_client операцией : Optional[pythonosc.udp_client.SimpleUDPClient] = с None
122 Записывает в self.device_recording значение None
125 Обновляет self._runtime_start_time операцией : Optional[float] = с None
127 Обновляет self.widget операцией : DeviceWidget = с None
```

<a id="sym-2113134"></a>

## init

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 129 · function

```
init(self, widget_class, icons)
```

AST · строки 129–153

```
131 Записывает в self.widget значение widget_class(self.name, self.device_hash, self.address, icons)
133 Вызывает self.widget.signal_device_name_changed.connect(self.on_device_name_changed)
134 Вызывает self.widget.signal_address_changed.connect(self.on_address_changed)
138 Записывает в self_weak_ref значение weakref.ref(self)
140 Вложенное определение — def on_address_changed_weak(old_address, new_address):
145 Вызывает self.setting_address.signal_setting_changed.connect(on_address_changed_weak)
147 Вызывает self.disable_override_style_on_device_only_settings()
151 Вызывает CONFIG.register_device_settings( self.device_type, self.name, self.device_settings(), self.setting_overrides())
```

<a id="sym-2113135"></a>

## init::on_address_changed_weak

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 140 · function

```
init::on_address_changed_weak(old_address, new_address)
```

AST · строки 140–143

```
141 Записывает в self_instance значение self_weak_ref()
142 Если self_instance is not None and self_instance.widget is not None
143   Вызывает self_instance.widget.on_address_changed(new_address)
```

<a id="sym-2113136"></a>

## on_device_name_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 155 · function

```
on_device_name_changed(self, new_name)
```

AST · строки 155–159

```
156 Если self.name != new_name
157   Записывает в old_name значение self.name
158   Записывает в self.name значение new_name
159   Вызывает CONFIG.on_device_name_changed(old_name, new_name)
```

<a id="sym-2113137"></a>

## on_address_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 161 · function

```
on_address_changed(self, new_address)
```

AST · строки 161–163

```
162 Если self.address != new_address
163   Записывает в self.address значение new_address
```

<a id="sym-2113138"></a>

## disable_override_style_on_device_only_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 165 · function

```
disable_override_style_on_device_only_settings(self)
```

AST · строки 165–173

```
166 Операция — ''' If a given setting does not exist in the plugin settings, then there is
    no point in supporting override highlights. If we don't do this, we may get override highlights on device instance properties that don't have a plugin
    value.
    '''
171 Цикл — for setting in self.device_settings()
172   Если setting.attr_name not in self.plugin_settings()
173     Записывает в setting.allow_override_style значение False
```

<a id="sym-2113139"></a>

## device_type

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 176 · function

```
device_type(self)
```

AST · строки 176–177

```
177 Возвращает self.__class__.__name__.split("Device", 1)[1]
```

<a id="sym-2113140"></a>

## load_plugin_icons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 180 · function

```
load_plugin_icons(cls)
```

AST · строки 180–191

```
181 Записывает в plugin_name значение cls.__name__.split("Device", 1)[1]
182 Записывает в plugin_dir значение plugin_name.lower()
183 Записывает в icon_dir значение os.path.join(os.path.dirname(__file__), plugin_dir, "icons")
184 Записывает в icons значение {}
185 Цикл — for _, _, files in os.walk(icon_dir)
186   Цикл — for fname in files
187     Записывает в state, _ значение os.path.splitext(fname)
188     Записывает в icon_path значение os.path.join(icon_dir, fname)
189     Записывает в icon значение icons[state] = QtGui.QIcon()
190     Вызывает icon.addFile(icon_path)
191 Возвращает icons
```

<a id="sym-2113141"></a>

## reset_csettings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 194 · function

```
reset_csettings(cls)
```

AST · строки 194–196

```
195 Цикл — for csetting in cls.csettings.values()
196   Вызывает csetting.reset()
```

<a id="sym-2113142"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 199 · function

```
list[Setting] plugin_settings(cls)
```

AST · строки 199–201

```
201 Возвращает list(cls.csettings.values())
```

<a id="sym-2113143"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 203 · function

```
list[Setting] device_settings(self)
```

AST · строки 203–205

```
205 Возвращает [self.setting_address]
```

<a id="sym-2113144"></a>

## setting_overrides

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 207 · function

```
setting_overrides(self)
```

AST · строки 207–210

```
210 Возвращает []
```

<a id="sym-2113145"></a>

## name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 213 · function

```
str name(self)
```

AST · строки 213–214

```
214 Возвращает self._name
```

<a id="sym-2113146"></a>

## name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 217 · function

```
name(self, value: str)
```

AST · строки 217–220

```
218 Если self._name == value
219   Завершает вызов без значения
220 Записывает в self._name значение value
```

<a id="sym-2113147"></a>

## category_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 223 · function

```
category_name(self)
```

AST · строки 223–224

```
224 Возвращает self.device_type
```

<a id="sym-2113148"></a>

## plugin_header_widget_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 227 · function

```
plugin_header_widget_config(cls)
```

AST · строки 227–231

```
228 Операция — """
    Combination of widgets that will be visualized in the plugin header.
    """
231 Возвращает PluginHeaderWidgets.CONNECT_BUTTON
```

<a id="sym-2113149"></a>

## is_recording_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 234 · function

```
is_recording_device(self)
```

AST · строки 234–235

```
235 Возвращает Device.csettings['is_recording_device'].get_value(self.name)
```

<a id="sym-2113150"></a>

## is_recording_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 238 · function

```
is_recording_device(self, value)
```

AST · строки 238–241

```
239 Вызывает Device.csettings['is_recording_device'].update_value(value)
240 Вызывает self.device_qt_handler.signal_device_is_recording_device_changed.emit( self, value)
```

<a id="sym-2113151"></a>

## address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 244 · function

```
str address(self)
```

AST · строки 244–245

```
245 Возвращает self.setting_address.get_value()
```

<a id="sym-2113152"></a>

## address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 248 · function

```
address(self, value: str)
```

AST · строки 248–249

```
249 Вызывает self.setting_address.update_value(value)
```

<a id="sym-2113153"></a>

## status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 252 · function

```
status(self)
```

AST · строки 252–253

```
253 Возвращает self._status
```

<a id="sym-2113154"></a>

## status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 256 · function

```
status(self, value: DeviceStatus)
```

AST · строки 256–267

```
257 Записывает в previous_status значение self._status
258 Записывает в self._status значение value
261 Если value == DeviceStatus.OPEN and previous_status != DeviceStatus.OPEN
262   Записывает в self._runtime_start_time значение time.time()
263 Иначе, если previous_status == DeviceStatus.OPEN and value != DeviceStatus.OPEN
264   Записывает в self._runtime_start_time значение None
266 Вызывает self.device_qt_handler.signal_device_status_changed.emit( self, previous_status)
```

<a id="sym-2113155"></a>

## is_disconnected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 270 · function

```
is_disconnected(self)
```

AST · строки 270–272

```
271 Возвращает self.status in { DeviceStatus.DISCONNECTED, DeviceStatus.CONNECTING}
```

<a id="sym-2113156"></a>

## get_runtime_string

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 274 · function

```
Optional[str] get_runtime_string(self)
```

AST · строки 274–300

```
275 Операция — ''' Returns a string representing how long the device has been running.
    If the device is not actually running, returns None.

    Shows hours when >= 1 hour, and days when >= 24 hours.

    e.g.
              "01:02" (1 min, 2 seconds)
           "01:02:03" (1 hour, 2 minutes, 3 seconds)
        "1d 02:03:04" (1 day, 2 hours, 3 minutes, 4 seconds)
    '''
286 Если self.status != DeviceStatus.OPEN or self._runtime_start_time is None
287   Возвращает None
289 Записывает в runtime_seconds значение int(time.time() - self._runtime_start_time)
290 Записывает в days значение runtime_seconds // 86400
291 Записывает в hours значение (runtime_seconds % 86400) // 3600
292 Записывает в minutes значение (runtime_seconds % 3600) // 60
293 Записывает в seconds значение runtime_seconds % 60
295 Если days > 0
296   Возвращает f"{days}d {hours:02d}:{minutes:02d}:{seconds:02d}"
297 Иначе, если hours > 0
298   Возвращает f"{hours:02d}:{minutes:02d}:{seconds:02d}"
299 Иначе
300   Возвращает f"{minutes:02d}:{seconds:02d}"
```

<a id="sym-2113157"></a>

## project_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 303 · function

```
project_changelist(self)
```

AST · строки 303–304

```
304 Возвращает self._project_changelist
```

<a id="sym-2113158"></a>

## project_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 307 · function

```
project_changelist(self, value: Optional[int | str])
```

AST · строки 307–310

```
308 Записывает в self._project_changelist значение value
309 Вызывает self.device_qt_handler.signal_device_project_changelist_changed.emit( self)
```

<a id="sym-2113159"></a>

## engine_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 313 · function

```
engine_changelist(self)
```

AST · строки 313–314

```
314 Возвращает self._engine_changelist
```

<a id="sym-2113160"></a>

## engine_changelist

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 317 · function

```
engine_changelist(self, value: Optional[int | str])
```

AST · строки 317–320

```
318 Записывает в self._engine_changelist значение value
319 Вызывает self.device_qt_handler.signal_device_engine_changelist_changed.emit( self)
```

<a id="sym-2113161"></a>

## device_osc_port

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 323 · function

```
int device_osc_port(self)
```

AST · строки 323–324

```
324 Выбрасывает исключение — raise NotImplementedError()
```

<a id="sym-2113162"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 326 · function

```
set_slate(self, value)
```

AST · строки 326–327

```
327 Операция — pass
```

<a id="sym-2113163"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 329 · function

```
set_take(self, value)
```

AST · строки 329–330

```
330 Операция — pass
```

<a id="sym-2113164"></a>

## connecting_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 333 · function

```
connecting_listener(self)
```

AST · строки 333–343

```
335 Если threading.current_thread() is not threading.main_thread()
336   Вызывает QtCore.QMetaObject.invokeMethod( self, 'connecting_listener', QtCore.Qt.QueuedConnection)
338   Завершает вызов без значения
342 Если self.status == DeviceStatus.DISCONNECTED
343   Записывает в self.status значение DeviceStatus.CONNECTING
```

<a id="sym-2113165"></a>

## connect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 346 · function

```
connect_listener(self)
```

AST · строки 346–356

```
348 Если threading.current_thread() is not threading.main_thread()
349   Вызывает QtCore.QMetaObject.invokeMethod( self, 'connect_listener', QtCore.Qt.QueuedConnection)
351   Завершает вызов без значения
355 Если self.is_disconnected
356   Записывает в self.status значение DeviceStatus.CLOSED
```

<a id="sym-2113166"></a>

## disconnect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 359 · function

```
disconnect_listener(self)
```

AST · строки 359–366

```
361 Если threading.current_thread() is not threading.main_thread()
362   Вызывает QtCore.QMetaObject.invokeMethod( self, 'disconnect_listener', QtCore.Qt.QueuedConnection)
364   Завершает вызов без значения
366 Записывает в self.status значение DeviceStatus.DISCONNECTED
```

<a id="sym-2113167"></a>

## setup_osc_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 368 · function

```
setup_osc_client(self, osc_port)
```

AST · строки 368–378

```
369 Защищённый блок — try
370   Вызывает LOGGER.osc( f'{self.name}: (Re)creating OSC client ' f'{self.address}:{osc_port}')
374   Записывает в self.osc_client значение pythonosc.udp_client.SimpleUDPClient( self.address, osc_port)
376   Обработчик исключения — except socket.gaierror as exc
377     Вызывает LOGGER.error(f'{self.name}: Invalid OSC server address', exc_info=exc)
```

<a id="sym-2113168"></a>

## _check_recreate_osc_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 380 · function

```
_check_recreate_osc_client(self)
```

AST · строки 380–385

```
381 Если self.osc_client is not None
382   Записывает в address_changed значение self.osc_client._address != self.address
383   Записывает в port_changed значение self.osc_client._port != self.device_osc_port
384   Если address_changed or port_changed
385     Вызывает self.setup_osc_client(self.device_osc_port)
```

<a id="sym-2113169"></a>

## send_osc_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 387 · function

```
send_osc_message(self, command, value, log=True)
```

AST · строки 387–401

```
388 Если not self.osc_client
389   Вызывает self.setup_osc_client(self.device_osc_port)
391 Если log
392   Вызывает LOGGER.osc( f'OSC Server: Sending {command} {value} ' f'to {self.name} ({self.address})')
396 Защищённый блок — try
397   Вызывает self.osc_client.send_message(command, value)
398   Обработчик исключения — except socket.gaierror as e
399     Вызывает LOGGER.error( f'{self.name}: Incorrect address when sending ' f'OSC message. {e}')
```

<a id="sym-2113170"></a>

## record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 403 · function

```
record_start(self, slate, take, description)
```

AST · строки 403–407

```
404 Если self.is_disconnected or not self.is_recording_device
405   Завершает вызов без значения
407 Вызывает self.send_osc_message(osc.RECORD_START, [slate, take, description])
```

<a id="sym-2113171"></a>

## record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 409 · function

```
record_stop(self)
```

AST · строки 409–414

```
410 Если (self.status != DeviceStatus.RECORDING or not self.is_recording_device)
412   Завершает вызов без значения
414 Вызывает self.send_osc_message(osc.RECORD_STOP, 1)
```

<a id="sym-2113172"></a>

## record_start_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 416 · function

```
record_start_confirm(self, timecode)
```

AST · строки 416–419

```
417 Записывает в self.device_recording значение self.new_device_recording( self.name, self.device_type, timecode)
419 Записывает в self.status значение DeviceStatus.RECORDING
```

<a id="sym-2113173"></a>

## record_stop_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 421 · function

```
record_stop_confirm(self, timecode, paths=None)
```

AST · строки 421–427

```
422 Если self.device_recording
423   Записывает в self.device_recording.timecode_out значение timecode
424   Если paths
425     Записывает в self.device_recording.paths значение paths
427 Записывает в self.status значение DeviceStatus.READY
```

<a id="sym-2113174"></a>

## get_device_recording

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 429 · function

```
get_device_recording(self)
```

AST · строки 429–430

```
430 Возвращает self.device_recording
```

<a id="sym-2113175"></a>

## transport_paths

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 432 · function

```
transport_paths(self, device_recording)
```

AST · строки 432–439

```
433 Операция — """
    Return the transport paths for the passed in device_recording
    This is used to create TransportJobs. If the device does not specify
    which paths it should transport, then no jobs will be moved to the
    transport path.
    """
439 Возвращает device_recording.paths
```

<a id="sym-2113176"></a>

## transport_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 441 · function

```
transport_file(self, device_path, output_dir)
```

AST · строки 441–442

```
442 Операция — pass
```

<a id="sym-2113177"></a>

## process_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 444 · function

```
process_file(self, device_path, output_path)
```

AST · строки 444–445

```
445 Операция — pass
```

<a id="sym-2113178"></a>

## device_widget_registered

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 447 · function

```
device_widget_registered(self, device_widget)
```

AST · строки 447–451

```
448 Операция — ''' Called when the device's widget is registered You could connect to its signals here. '''
451 Операция — pass
```

<a id="sym-2113179"></a>

## should_allow_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 453 · function

```
bool should_allow_exit(self, close_req_id: int)
```

AST · строки 453–459

```
454 Операция — '''
    Returning `False` will interrupt an attempt to exit Switchboard.
    Can be used as an opportunity to prompt with a message box, etc.
    `close_req_id` is unique per exit request/attempt.
    '''
459 Возвращает True
```

<a id="sym-2113180"></a>

## new_device_recording

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 462 · function

```
new_device_recording(device_name, device_type, timecode_in)
```

AST · строки 462–471

```
463 Операция — """
    Create a new DeviceRecording
    """
466 Записывает в device_recording значение recording.DeviceRecording()
467 Записывает в device_recording.device_name значение device_name
468 Записывает в device_recording.device_type значение device_type
469 Записывает в device_recording.timecode_in значение timecode_in
471 Возвращает device_recording
```

<a id="sym-2113181"></a>

## plug_into_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 474 · function

```
plug_into_ui(cls, menubar, tabs)
```

AST · строки 474–477

```
475 Операция — ''' Plugins can take this opportunity to add their own options to the UI
    '''
477 Операция — pass
```

<a id="sym-2113182"></a>

## close_all_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 480 · function

```
close_all_devices(cls, devices)
```

AST · строки 480–492

```
481 Операция — '''
    Handle closing all devices of this type when "Stop all" button is pressed.
    Override this method to customize behavior for specific device types.
    Default implementation closes each device individually.
    '''
486 Цикл — for device in devices
487   Защищённый блок — try
488     Записывает в open_button значение device.widget.open_button
489     Если open_button.isEnabled() and open_button.isChecked()
490       Вызывает device.widget._close()
491     Обработчик исключения — except Exception
492       Операция — pass
```

<a id="sym-2113183"></a>

## added_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 495 · function

```
added_device(cls, device)
```

AST · строки 495–498

```
496 Операция — ''' DeviceManager informing that this plugin device has been created and added.
    '''
498 Операция — pass
```

<a id="sym-2113184"></a>

## removed_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 501 · function

```
removed_device(cls, device)
```

AST · строки 501–504

```
502 Операция — ''' DeviceManager informing that this plugin device has been removed.
    '''
504 Операция — pass
```

<a id="sym-2113185"></a>

## all_devices_added

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 507 · function

```
all_devices_added(cls)
```

AST · строки 507–510

```
508 Операция — ''' Called after the device manager adds all the devices of this type
    '''
510 Операция — pass
```

<a id="sym-2113186"></a>

## sort_setting_categories

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_base.py, строка 513 · function

```
OrderedDict sort_setting_categories(cls, categories: Dict)
```

AST · строки 513–515

```
514 Операция — ''' Sort the settings categories so that they are shown in the desired order '''
515 Возвращает OrderedDict(categories)
```

<a id="sym-2113187"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 25 · function

```
__init__(self)
```

AST · строки 25–32

```
26 Вызывает super().__init__()
28 Обновляет self._plugins, self._plugin_widgets, self._plugin_icons операцией = \ с self.find_available_device_plugins()
31 Обновляет self._devices операцией : Dict[int, Device] = с {}
32 Записывает в self._device_name_validator значение DeviceNameValidator(self)
```

<a id="sym-2113188"></a>

## add_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 34 · function

```
add_devices(self, device_config)
```

AST · строки 34–41

```
35 Цикл — for device_type, devices in device_config.items()
36   Цикл — for device in devices
37     Вызывает self._add_device(device_type, device["name"], device["address"], **device["kwargs"])
40 Цикл — for device_cls in self._plugins.values()
41   Вызывает device_cls.all_devices_added()
```

<a id="sym-2113189"></a>

## _add_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 43 · function

```
_add_device(self, device_type, name, address, **kwargs)
```

AST · строки 43–61

```
44 Записывает в device_cls_name значение device_type
45 Если device_cls_name not in self._plugins
46   Вызывает LOGGER.error(f"Could not find plugin for {device_type} in {DEVICE_PLUGIN_PACKAGE}")
47   Возвращает None
49 Записывает в device значение self._plugins[device_cls_name](name, address, **kwargs)
50 Записывает в widget_class значение self._plugin_widgets[device_cls_name]
51 Записывает в icons значение self._plugin_icons[device_cls_name] if device_cls_name in self._plugin_icons.keys() else None
52 Вызывает device.init(widget_class, icons)
53 Записывает в self._devices[device.device_hash] значение device
55 Вызывает device.widget.set_name_validator(self._device_name_validator)
58 Вызывает device.__class__.added_device(device)
60 Вызывает self.signal_device_added.emit(device)
61 Возвращает device
```

<a id="sym-2113190"></a>

## find_available_device_plugins

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 63 · function

```
find_available_device_plugins(self)
```

AST · строки 63–92

```
64 Записывает в plugin_modules значение self._find_plugin_modules()
66 Обновляет found_plugins операцией : Dict[str, Type[Device]] = с {}
67 Обновляет plugin_widgets операцией : Dict[str, Type[DeviceWidget]] = с {}
69 Цикл — for plugin in plugin_modules
70   Защищённый блок — try
71     Записывает в plugin_module значение importlib.import_module(plugin)
72     Обработчик исключения — except
73       Вызывает LOGGER.error(f"Error while loading plugin: {plugin}\n\n=== Traceback BEGIN ===\n{traceback.format_exc()}=== Traceback END ===\n")
74       Переходит к следующей итерации — continue
76   Записывает в members значение inspect.getmembers(plugin_module, inspect.isclass)
78   Цикл — for (name, c) in members: # only add classes that are a sub-class of Device but not Device itself
80     Если issubclass(c, Device) and (c is not Device)
81       Записывает в display_name значение utils.remove_prefix(name, "Device")
82       Записывает в found_plugins[display_name] значение c
83     Иначе, если issubclass(c, DeviceWidget) and (c is not DeviceWidget)
84       Записывает в display_name значение utils.remove_prefix(name, "DeviceWidget")
85       Записывает в plugin_widgets[display_name] значение c
87 Записывает в plugin_icons значение {}
89 Цикл — for name, plugin in found_plugins.items()
90   Записывает в plugin_icons[name] значение plugin.load_plugin_icons()
92 Возвращает found_plugins, plugin_widgets, plugin_icons
```

<a id="sym-2113191"></a>

## _find_plugin_modules

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 94 · function

```
_find_plugin_modules(self)
```

AST · строки 94–108

```
95 Операция — ''' Discovers and returns qualified import paths for plugins. '''
96 Обновляет plugin_modules операцией : List[str] = с []
97 Записывает в device_subdirs значение next(os.walk(DEVICE_PLUGIN_PATH))[1]
99 Цикл — for subdir in device_subdirs
101   Записывает в module_name значение f"plugin_{subdir}"
102   Записывает в path значение os.path.join(DEVICE_PLUGIN_PATH, subdir, module_name + ".py")
104   Если os.path.exists(path)
105     Записывает в module значение ".".join([DEVICE_PLUGIN_PACKAGE, subdir, module_name])
106     Вызывает plugin_modules.append(module)
108 Возвращает plugin_modules
```

<a id="sym-2113192"></a>

## get_device_add_dialog

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 110 · function

```
get_device_add_dialog(self, device_type)
```

AST · строки 110–118

```
112 Если self._plugins[device_type].add_device_dialog is None
113   Записывает в dialog значение AddDeviceDialog(device_type, self.devices())
114 Иначе
115   Записывает в dialog значение self._plugins[device_type].add_device_dialog(self.devices())
117 Вызывает dialog.add_name_validator(self._device_name_validator)
118 Возвращает dialog
```

<a id="sym-2113193"></a>

## remove_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 120 · function

```
remove_device(self, device, update_config=True)
```

AST · строки 120–133

```
122 Вызывает self._devices.pop(device.device_hash)
125 Вызывает device.disconnect_listener()
128 Записывает в device.status значение DeviceStatus.DELETE
131 Вызывает device.__class__.removed_device(device)
133 Вызывает self.signal_device_removed.emit(device.device_hash, device.device_type, device.name, update_config)
```

<a id="sym-2113194"></a>

## remove_device_by_hash

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 135 · function

```
remove_device_by_hash(self, device_hash)
```

AST · строки 135–137

```
136 Записывает в device значение self.device_with_hash(device_hash)
137 Вызывает self.remove_device(device)
```

<a id="sym-2113195"></a>

## clear_device_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 139 · function

```
clear_device_list(self)
```

AST · строки 139–149

```
140 Операция — ''' Removes all device instances. 
    '''
142 Записывает в devices_being_removed значение list(self._devices.values())
144 Цикл — for device in devices_being_removed
145   Вызывает self.remove_device(device, update_config=False)
147 Если len(self._devices)
148   Вызывает LOGGER.error(f"{inspect.currentframe().f_code.co_name} failed to remove all devices one by one")
149   Вызывает self._devices.clear()
```

<a id="sym-2113196"></a>

## reset_plugins_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 151 · function

```
reset_plugins_settings(self, config)
```

AST · строки 151–161

```
152 Операция — ''' Resets all plugins' settings, including their values and overrides. This function should be called right after a new config is being loaded or created. '''
155 Цикл — for plugin in self._plugins.values()
156   Вызывает plugin.reset_csettings()
158 Цикл — for name, plugin in self._plugins.items()
159   Записывает в plugin_settings значение plugin.plugin_settings()
160   Вызывает config.register_plugin_settings(name, plugin_settings)
161   Вызывает config.load_plugin_settings(name, plugin_settings)
```

<a id="sym-2113197"></a>

## available_device_plugins

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 163 · function

```
available_device_plugins(self)
```

AST · строки 163–164

```
164 Возвращает self._plugins
```

<a id="sym-2113198"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 166 · function

```
plugin_settings(self, device_type)
```

AST · строки 166–167

```
167 Возвращает self._plugins[device_type].plugin_settings()
```

<a id="sym-2113199"></a>

## plugin_icons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 169 · function

```
plugin_icons(self, device_type)
```

AST · строки 169–170

```
170 Возвращает self._plugin_icons[device_type]
```

<a id="sym-2113200"></a>

## auto_connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 172 · function

```
auto_connect(self)
```

AST · строки 172–176

```
173 Цикл — for device in self._devices.values(): # Auto connect any devices
175   Если device.auto_connect
176     Вызывает device.connect_listener()
```

<a id="sym-2113201"></a>

## devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 178 · function

```
devices(self)
```

AST · строки 178–179

```
179 Возвращает list(self._devices.values())
```

<a id="sym-2113202"></a>

## devices_of_type

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 181 · function

```
devices_of_type(self, device_type)
```

AST · строки 181–182

```
182 Возвращает [device for device in self._devices.values() if device.device_type == device_type]
```

<a id="sym-2113203"></a>

## device_with_hash

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 184 · function

```
device_with_hash(self, device_hash)
```

AST · строки 184–188

```
185 Если device_hash not in self._devices
186   Возвращает None
188 Возвращает self._devices[device_hash]
```

<a id="sym-2113204"></a>

## device_with_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 190 · function

```
device_with_address(self, address)
```

AST · строки 190–194

```
191 Цикл — for device in self._devices.values()
192   Если device.address == address
193     Возвращает device
194 Возвращает None
```

<a id="sym-2113205"></a>

## device_with_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 196 · function

```
device_with_name(self, name)
```

AST · строки 196–200

```
197 Цикл — for device in self._devices.values()
198   Если device.name == name
199     Возвращает device
200 Возвращает None
```

<a id="sym-2113206"></a>

## is_name_unique

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 202 · function

```
is_name_unique(self, name)
```

AST · строки 202–206

```
203 Цикл — for device in self._devices.values()
204   Если device.name.lower() == name.lower()
205     Возвращает False
206 Возвращает True
```

<a id="sym-2113207"></a>

## plug_into_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 208 · function

```
plug_into_ui(self, menubar, tabs)
```

AST · строки 208–210

```
209 Цикл — for plugin in self._plugins.values()
210   Вызывает plugin.plug_into_ui(menubar, tabs)
```

<a id="sym-2113208"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 214 · function

```
__init__(self, device_manager, parent=None)
```

AST · строки 214–216

```
215 Вызывает super().__init__(parent)
216 Записывает в self.device_manager значение device_manager
```

<a id="sym-2113209"></a>

## validate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_manager.py, строка 218 · function

```
validate(self, input, pos)
```

AST · строки 218–221

```
219 Если self.device_manager.is_name_unique(input)
220   Возвращает QtGui.QValidator.Acceptable
221 Возвращает QtGui.QValidator.Intermediate
```

<a id="sym-2113210"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 18 · function

```
__init__(self, parent=None)
```

AST · строки 18–36

```
19 Вызывает super().__init__(parent, QtCore.Qt.ToolTip | QtCore.Qt.FramelessWindowHint)
21 Вызывает self.setAttribute(QtCore.Qt.WA_ShowWithoutActivating)
23 Записывает в self.label значение QtWidgets.QLabel()
24 Вызывает self.label.setWordWrap(True)
25 Записывает в layout значение QtWidgets.QVBoxLayout()
26 Вызывает layout.setContentsMargins(0, 0, 0, 0)
27 Вызывает layout.addWidget(self.label)
28 Вызывает self.setLayout(layout)
32 Записывает в self.update_timer значение QtCore.QTimer()
33 Вызывает self.update_timer.timeout.connect(self.update_content)
34 Вызывает self.update_timer.setInterval(1000)
36 Обновляет self.device операцией : Optional[Device] = с None
```

<a id="sym-2113211"></a>

## show_for_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 38 · function

```
show_for_device(self, device, position)
```

AST · строки 38–45

```
39 Операция — '''Show the tooltip for the given device at the given position.
    '''
41 Записывает в self.device значение device
42 Вызывает self.update_content()
43 Вызывает self.move(position)
44 Вызывает self.show()
45 Вызывает self.update_timer.start()
```

<a id="sym-2113212"></a>

## hide_tooltip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 47 · function

```
hide_tooltip(self)
```

AST · строки 47–52

```
48 Операция — ''' Hide the tooltip and stop updates.
    '''
50 Вызывает self.update_timer.stop()
51 Вызывает self.hide()
52 Записывает в self.device значение None
```

<a id="sym-2113213"></a>

## update_content

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 54 · function

```
update_content(self)
```

AST · строки 54–71

```
55 Операция — ''' Update the tooltip content the device's current running time. '''
58 Если not self.device or self.device.status != DeviceStatus.OPEN
59   Вызывает self.hide_tooltip()
60   Завершает вызов без значения
63 Записывает в runtime_str значение self.device.get_runtime_string()
65 Если runtime_str
66   Записывает в tooltip_text значение f"Device has been running for {runtime_str}"
67 Иначе
68   Записывает в tooltip_text значение "Device has been started"
70 Вызывает self.label.setText(tooltip_text)
71 Вызывает self.adjustSize()
```

<a id="sym-2113214"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 79 · function

```
__init__(self, parent=None)
```

AST · строки 79–80

```
80 Вызывает super().__init__(parent)
```

<a id="sym-2113215"></a>

## paintEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 82 · function

```
paintEvent(self, event)
```

AST · строки 82–86

```
83 Записывает в opt значение QtWidgets.QStyleOption()
84 Вызывает opt.initFrom(self)
85 Записывает в painter значение QtGui.QPainter(self)
86 Вызывает self.style().drawPrimitive(QtWidgets.QStyle.PE_Widget, opt, painter, self)
```

<a id="sym-2113216"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 94 · function

```
__init__(self, name, parent = None)
```

AST · строки 94–97

```
95 Вызывает super().__init__(parent)
96 Записывает в self.name значение name
97 Записывает в self._button значение None
```

<a id="sym-2113217"></a>

## __del__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 99 · function

```
__del__(self)
```

AST · строки 99–103

```
100 Защищённый блок — try
101   Вызывает CONFIG.MUSERVER_AUTO_JOIN.signal_setting_changed.disconnect(self.disable_enable_based_on_global)
102   Обработчик исключения — except (RuntimeError, TypeError)
103     Операция — pass
```

<a id="sym-2113218"></a>

## is_autojoin_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 105 · function

```
is_autojoin_enabled(self)
```

AST · строки 105–106

```
106 Возвращает self._button.isChecked()
```

<a id="sym-2113219"></a>

## set_autojoin_mu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 108 · function

```
set_autojoin_mu(self, is_checked)
```

AST · строки 108–111

```
109 Если is_checked is not self.is_autojoin_enabled()
110   Вызывает self._button.setChecked(is_checked)
111   Вызывает self._set_autojoin_mu(is_checked)
```

<a id="sym-2113220"></a>

## _set_autojoin_mu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 113 · function

```
_set_autojoin_mu(self, is_checked)
```

AST · строки 113–114

```
114 Вызывает self.signal_device_widget_autojoin_mu.emit(self)
```

<a id="sym-2113221"></a>

## get_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 116 · function

```
get_button(self)
```

AST · строки 116–117

```
117 Возвращает self._button
```

<a id="sym-2113222"></a>

## disable_enable_based_on_global

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 119 · function

```
disable_enable_based_on_global(self)
```

AST · строки 119–120

```
120 Вызывает self._button.setEnabled(CONFIG.MUSERVER_AUTO_JOIN.get_value())
```

<a id="sym-2113223"></a>

## make_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 122 · function

```
make_button(self, parent)
```

AST · строки 122–137

```
123 Операция — """
    Make a new device setting push button.
    """
126 Записывает в self._button значение sb_widgets.ControlQPushButton.create( icon_size=QtCore.QSize(15, 15), tool_tip=f'Toggle Auto-join for Multi-user Server', hover_focus=False, name='autojoin' )
133 Вызывает self.set_autojoin_mu(self.autojoin_mu_default)
134 Вызывает self._button.toggled.connect(self._set_autojoin_mu)
135 Вызывает CONFIG.MUSERVER_AUTO_JOIN.signal_setting_changed.connect(self.disable_enable_based_on_global)
136 Вызывает self.disable_enable_based_on_global()
137 Возвращает self._button
```

<a id="sym-2113224"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 155 · function

```
__init__(self, name, device_hash, address, icons, parent=None)
```

AST · строки 155–247

```
156 Вызывает super().__init__(parent)
159 Записывает в self.device_hash значение device_hash
160 Записывает в self.icons значение icons
163 Записывает в self.status_icon значение QtWidgets.QLabel()
164 Вызывает self.status_icon.setGeometry(0, 0, 11, 1)
165 Записывает в pixmap значение QtGui.QPixmap(":/icons/images/status_blank_disabled.png")
166 Вызывает self.status_icon.setPixmap(pixmap)
167 Вызывает self.status_icon.resize(pixmap.width(), pixmap.height())
170 Вызывает self.status_icon.setMouseTracking(True)
171 Записывает в self.status_icon.enterEvent значение self._on_status_icon_enter
172 Записывает в self.status_icon.leaveEvent значение self._on_status_icon_leave
175 Записывает в self.device_icon значение QtWidgets.QLabel()
176 Вызывает self.device_icon.setGeometry(0, 0, 40, 40)
177 Записывает в pixmap значение self.icon_for_state("enabled").pixmap(QtCore.QSize(40, 40))
178 Вызывает self.device_icon.setPixmap(pixmap)
179 Вызывает self.device_icon.resize(pixmap.width(), pixmap.height())
180 Вызывает self.device_icon.setMinimumSize(QtCore.QSize(60, 40))
181 Вызывает self.device_icon.setAlignment(QtCore.Qt.AlignCenter)
183 Записывает в self.name_validator значение None
184 Записывает в self.help_tool_tip значение QtWidgets.QToolTip()
187 Записывает в self.name_line_edit значение FramelessQLineEdit()
188 Вызывает self.name_line_edit.textChanged[str].connect(self.on_name_changed)
189 Вызывает self.name_line_edit.editingFinished.connect(self.on_name_edited)
191 Вызывает self.name_line_edit.setText(name)
192 Вызывает self.name_line_edit.setObjectName('device_name')
193 Вызывает self.name_line_edit.setMaximumSize(QtCore.QSize(150, 40))
197 Записывает в self.address_line_edit значение FramelessQLineEdit()
198 Вызывает self.address_line_edit.setObjectName('device_address')
199 Вызывает self.address_line_edit.setValidator(DeviceWidget.hostname_validator)
200 Вызывает self.address_line_edit.editingFinished.connect(self.on_address_edited)
201 Вызывает self.address_line_edit.setText(address)
202 Вызывает self.address_line_edit.setAlignment(QtCore.Qt.AlignCenter)
203 Вызывает self.address_line_edit.setMaximumSize(QtCore.QSize(100, 40))
207 Записывает в self.widget значение DeviceWidgetItem()
208 Записывает в self.edit_layout значение QtWidgets.QHBoxLayout()
209 Вызывает self.edit_layout.setContentsMargins(0,0,0,0)
210 Вызывает self.setLayout(self.edit_layout)
211 Вызывает self.edit_layout.addWidget(self.widget)
214 Записывает в self.layout значение QtWidgets.QHBoxLayout()
215 Вызывает self.layout.setContentsMargins(20, 2, 20, 2)
216 Вызывает self.layout.setSpacing(2)
217 Вызывает self.widget.setLayout(self.layout)
219 Вызывает self.add_widget_to_layout(self.status_icon)
220 Вызывает self.add_widget_to_layout(self.device_icon)
221 Вызывает self.add_widget_to_layout(self.name_line_edit)
222 Вызывает self.add_widget_to_layout(self.address_line_edit)
224 Записывает в spacer значение QtWidgets.QSpacerItem(0, 20, QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Minimum)
225 Вызывает self.add_item_to_layout(spacer)
231 Цикл — for label in [self.name_line_edit, self.address_line_edit]
232   Вызывает sb_widgets.set_qt_property(label, 'disconnected', True)
235 Обновляет self.control_buttons операцией : Dict[str, sb_widgets.ControlQPushButton] = с {}
238 Записывает в self._current_device значение None
239 Записывает в self._runtime_tooltip значение DeviceRunningTimeTooltip(self)
242 Записывает в self._tooltip_delay_timer значение QtCore.QTimer()
243 Вызывает self._tooltip_delay_timer.setSingleShot(True)
244 Вызывает self._tooltip_delay_timer.timeout.connect(self._show_delayed_tooltip)
245 Записывает в self._pending_tooltip_pos значение None
247 Вызывает self._add_control_buttons()
```

<a id="sym-2113225"></a>

## add_widget_to_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 249 · function

```
add_widget_to_layout(self, widget)
```

AST · строки 249–252

```
250 Операция — ''' Adds a widget to the layout '''
252 Вызывает self.layout.addWidget(widget)
```

<a id="sym-2113226"></a>

## add_item_to_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 254 · function

```
add_item_to_layout(self, item)
```

AST · строки 254–257

```
255 Операция — ''' Adds an item to the layout '''
257 Вызывает self.layout.addItem(item)
```

<a id="sym-2113227"></a>

## can_sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 259 · function

```
can_sync(self)
```

AST · строки 259–260

```
260 Возвращает False
```

<a id="sym-2113228"></a>

## can_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 262 · function

```
can_build(self)
```

AST · строки 262–263

```
263 Возвращает False
```

<a id="sym-2113229"></a>

## icon_for_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 265 · function

```
icon_for_state(self, state)
```

AST · строки 265–272

```
266 Если state in self.icons.keys()
267   Возвращает self.icons[state]
268 Иначе
269   Если "enabled" in self.icons.keys()
270     Возвращает self.icons["enabled"]
271   Иначе
272     Возвращает QtGui.QIcon()
```

<a id="sym-2113230"></a>

## set_name_validator

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 274 · function

```
set_name_validator(self, name_validator)
```

AST · строки 274–275

```
275 Записывает в self.name_validator значение name_validator
```

<a id="sym-2113231"></a>

## on_name_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 277 · function

```
on_name_changed(self, text)
```

AST · строки 277–290

```
278 Если not self.name_validator
279   Завершает вызов без значения
281 Если self.name_validator.validate(text, self.name_line_edit.cursorPosition()) != QtGui.QValidator.State.Acceptable
282   Записывает в rect значение self.name_line_edit.parent().mapToGlobal(self.name_line_edit.geometry().topRight())
283   Вызывает self.help_tool_tip.showText(rect, "Names must be unique")
285   Вызывает sb_widgets.set_qt_property(self.name_line_edit, "input_error", True)
286   Записывает в self.name_line_edit.is_valid значение False
287 Иначе
288   Записывает в self.name_line_edit.is_valid значение True
289   Вызывает sb_widgets.set_qt_property(self.name_line_edit, "input_error", False)
290   Вызывает self.help_tool_tip.hideText()
```

<a id="sym-2113232"></a>

## on_name_edited

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 292 · function

```
on_name_edited(self)
```

AST · строки 292–298

```
293 Записывает в new_value значение self.name_line_edit.text()
295 Если self.name_line_edit.is_valid and self.name_line_edit.current_text != new_value
296   Вызывает sb_widgets.set_qt_property(self.name_line_edit, "input_error", False)
298   Вызывает self.signal_device_name_changed.emit(new_value)
```

<a id="sym-2113233"></a>

## on_address_edited

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 300 · function

```
on_address_edited(self)
```

AST · строки 300–306

```
301 Записывает в new_value значение self.address_line_edit.text()
303 Если self.address_line_edit.is_valid and self.address_line_edit.current_text != new_value
304   Вызывает sb_widgets.set_qt_property(self.address_line_edit, "input_error", False)
306   Вызывает self.signal_address_changed.emit(new_value)
```

<a id="sym-2113234"></a>

## on_address_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 308 · function

```
on_address_changed(self, new_address)
```

AST · строки 308–309

```
309 Вызывает self.address_line_edit.setText(new_address)
```

<a id="sym-2113235"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 311 · function

```
_add_control_buttons(self)
```

AST · строки 311–312

```
312 Операция — pass
```

<a id="sym-2113236"></a>

## _on_status_icon_enter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 314 · function

```
_on_status_icon_enter(self, event)
```

AST · строки 314–326

```
315 Операция — ''' Show custom tooltip when mouse enters status icon.
    '''
318 Если self._current_device and self._current_device.status == DeviceStatus.OPEN
320   Записывает в self._pending_tooltip_pos значение QtGui.QCursor.pos() + QtCore.QPoint(10, 10)
323   Вызывает self._tooltip_delay_timer.start(700)
324 Иначе
326   Вызывает self._show_regular_tooltip()
```

<a id="sym-2113237"></a>

## _on_status_icon_leave

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 328 · function

```
_on_status_icon_leave(self, event)
```

AST · строки 328–333

```
329 Операция — ''' Hide custom tooltip when mouse leaves status icon.
    '''
332 Вызывает self._tooltip_delay_timer.stop()
333 Вызывает self._runtime_tooltip.hide_tooltip()
```

<a id="sym-2113238"></a>

## _show_delayed_tooltip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 335 · function

```
_show_delayed_tooltip(self)
```

AST · строки 335–339

```
336 Операция — ''' Show the custom tooltip after delay.
    '''
338 Если self._current_device and self._current_device.status == DeviceStatus.OPEN and self._pending_tooltip_pos
339   Вызывает self._runtime_tooltip.show_for_device(self._current_device, self._pending_tooltip_pos)
```

<a id="sym-2113239"></a>

## _show_regular_tooltip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 341 · function

```
_show_regular_tooltip(self)
```

AST · строки 341–356

```
342 Операция — ''' Show the appropriate regular tooltip based on device status.
    '''
345 Если not self._current_device
346   Завершает вызов без значения
348 Записывает в status значение self._current_device.status
349 Если status >= DeviceStatus.READY
350   Вызывает self.status_icon.setToolTip("Ready to start recording")
351 Иначе, если status == DeviceStatus.DISCONNECTED
352   Вызывает self.status_icon.setToolTip("Disconnected")
353 Иначе, если status == DeviceStatus.CONNECTING
354   Вызывает self.status_icon.setToolTip("Connecting...")
355 Иначе
356   Вызывает self.status_icon.setToolTip("Connected")
```

<a id="sym-2113240"></a>

## update_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 358 · function

```
update_status(self, status, previous_status, device=None)
```

AST · строки 358–415

```
360 Записывает в self._current_device значение device
363 Если status >= DeviceStatus.READY
364   Вызывает self.status_icon.setPixmap(QtGui.QPixmap(":/icons/images/status_green.png"))
365   Вызывает self.status_icon.setToolTip("Ready to start recording")
366 Иначе, если status == DeviceStatus.DISCONNECTED
367   Записывает в pixmap значение QtGui.QPixmap(":/icons/images/status_blank_disabled.png")
368   Вызывает self.status_icon.setPixmap(pixmap)
369   Вызывает self.status_icon.setToolTip("Disconnected")
370 Иначе, если status == DeviceStatus.CONNECTING
371   Записывает в pixmap значение QtGui.QPixmap(":/icons/images/status_orange.png")
372   Вызывает self.status_icon.setPixmap(pixmap)
373   Вызывает self.status_icon.setToolTip("Connecting...")
374 Иначе, если status == DeviceStatus.OPEN
375   Записывает в pixmap значение QtGui.QPixmap(":/icons/images/status_orange.png")
376   Вызывает self.status_icon.setPixmap(pixmap)
378   Вызывает self.status_icon.setToolTip("")
379 Иначе
380   Вызывает self.status_icon.setPixmap(QtGui.QPixmap(":/icons/images/status_cyan.png"))
381   Вызывает self.status_icon.setToolTip("Connected")
384 Если status in {DeviceStatus.DISCONNECTED, DeviceStatus.CONNECTING}
385   Цикл — for label in [self.name_line_edit, self.address_line_edit]
386     Вызывает sb_widgets.set_qt_property(label, 'disconnected', True)
388   Записывает в pixmap значение self.icon_for_state("disabled").pixmap(QtCore.QSize(40, 40))
389   Вызывает self.device_icon.setPixmap(pixmap)
391   Если status == DeviceStatus.DISCONNECTED
393     Вызывает self.name_line_edit.setReadOnly(False)
394     Вызывает self.address_line_edit.setReadOnly(False)
395   Иначе, если status == DeviceStatus.CONNECTING
397     Вызывает self.name_line_edit.setReadOnly(True)
398     Вызывает self.address_line_edit.setReadOnly(True)
399 Иначе, если ((previous_status in {DeviceStatus.DISCONNECTED, DeviceStatus.CONNECTING}) and status > DeviceStatus.CONNECTING)
401   Цикл — for label in [self.name_line_edit, self.address_line_edit]
402     Вызывает sb_widgets.set_qt_property(label, 'disconnected', False)
404   Записывает в pixmap значение self.icon_for_state("enabled").pixmap(QtCore.QSize(40, 40))
405   Вызывает self.device_icon.setPixmap(pixmap)
408   Вызывает self.name_line_edit.setReadOnly(True)
409   Вызывает self.address_line_edit.setReadOnly(True)
412 Если status == DeviceStatus.RECORDING
413   Вызывает sb_widgets.set_qt_property(self.widget, 'recording', True)
414 Иначе
415   Вызывает sb_widgets.set_qt_property(self.widget, 'recording', False)
```

<a id="sym-2113241"></a>

## resizeEvent

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 417 · function

```
resizeEvent(self, event)
```

AST · строки 417–425

```
418 Вызывает super().resizeEvent(event)
420 Записывает в width значение event.size().width()
422 Если width < sb_widgets.DEVICE_WIDGET_HIDE_ADDRESS_WIDTH
423   Вызывает self.address_line_edit.hide()
424 Иначе
425   Вызывает self.address_line_edit.show()
```

<a id="sym-2113242"></a>

## assign_button_to_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 427 · function

```
assign_button_to_name(self, name, button)
```

AST · строки 427–429

```
428 Если name
429   Записывает в self.control_buttons[name] значение button
```

<a id="sym-2113243"></a>

## add_control_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 431 · function

```
add_control_button(self, *args, name: Optional[str] = None, **kwargs)
```

AST · строки 431–437

```
432 Записывает в button значение sb_widgets.ControlQPushButton.create(*args, name=name, **kwargs)
434 Вызывает self.add_widget_to_layout(button)
436 Вызывает self.assign_button_to_name(name, button)
437 Возвращает button
```

<a id="sym-2113244"></a>

## populate_context_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 439 · function

```
populate_context_menu(self, cmenu: QtWidgets.QMenu)
```

AST · строки 439–441

```
440 Операция — ''' Called to populate the given context menu with any desired actions'''
441 Операция — pass
```

<a id="sym-2113245"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 445 · function

```
__init__(self, device_type, existing_devices, parent=None)
```

AST · строки 445–474

```
446 Вызывает super().__init__(parent=parent, f=QtCore.Qt.WindowCloseButtonHint)
448 Записывает в self.device_type значение device_type
449 Вызывает self.setWindowTitle(f"Add {self.device_type} Device")
451 Записывает в self.name_field значение QtWidgets.QLineEdit(self)
452 Вызывает self.name_field.textChanged.connect(lambda: self.refresh_validity())
454 Записывает в self.address_field значение QtWidgets.QLineEdit(self)
455 Вызывает self.address_field.setValidator(DeviceWidget.hostname_validator)
456 Вызывает self.address_field.textChanged.connect(lambda: self.refresh_validity())
458 Записывает в self.form_layout значение QtWidgets.QFormLayout()
459 Вызывает self.form_layout.addRow("Name", self.name_field)
460 Вызывает self.form_layout.addRow("Address", self.address_field)
462 Записывает в layout значение QtWidgets.QVBoxLayout()
463 Вызывает layout.insertLayout(0, self.form_layout)
465 Записывает в self.button_box значение QtWidgets.QDialogButtonBox(QtWidgets.QDialogButtonBox.Ok | QtWidgets.QDialogButtonBox.Cancel)
466 Записывает в self.ok_btn значение self.button_box.button(QtWidgets.QDialogButtonBox.StandardButton.Ok)
467 Записывает в self.cancel_btn значение self.button_box.button(QtWidgets.QDialogButtonBox.StandardButton.Cancel)
469 Вызывает self.button_box.accepted.connect(lambda: self.accept())
470 Вызывает self.button_box.rejected.connect(lambda: self.reject())
471 Вызывает layout.addWidget(self.button_box)
473 Вызывает self.setLayout(layout)
474 Вызывает self.refresh_validity()
```

<a id="sym-2113246"></a>

## add_name_validator

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 476 · function

```
add_name_validator(self, validator)
```

AST · строки 476–478

```
477 Если self.name_field
478   Вызывает self.name_field.setValidator(validator)
```

<a id="sym-2113247"></a>

## refresh_validity

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 480 · function

```
refresh_validity(self)
```

AST · строки 480–487

```
481 Записывает в name_valid значение self.name_field.hasAcceptableInput()
482 Записывает в addr_valid значение self.address_field.hasAcceptableInput()
484 Вызывает sb_widgets.set_qt_property(self.name_field, 'validation', 'acceptable' if name_valid else 'intermediate')
485 Вызывает sb_widgets.set_qt_property(self.address_field, 'validation', 'acceptable' if addr_valid else 'intermediate')
487 Вызывает self.ok_btn.setEnabled(name_valid and addr_valid)
```

<a id="sym-2113248"></a>

## devices_to_add

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 489 · function

```
devices_to_add(self)
```

AST · строки 489–490

```
490 Возвращает [{"type": self.device_type, "name": self.name_field.text(), "address": self.address_field.text(), "kwargs": {}}]
```

<a id="sym-2113249"></a>

## devices_to_remove

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/device_widget_base.py, строка 492 · function

```
devices_to_remove(self)
```

AST · строки 492–493

```
493 Возвращает []
```

<a id="sym-2113250"></a>

## unresponsive_kipro

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 17 · function

```
unresponsive_kipro(f)
```

AST · строки 17–36

```
18 Операция — """
    Decorator to gracefully disconnect if a KiPro command comes back with
    kipro.UnresponsiveTargetError.
    """
22 Операция — @wraps(f) def wrapped(self, *args, **kwargs): try: from .thirdparty.aja.embedded.rest import kipro return f(self, *args, **kwargs) except kipro.UnresponsiveTargetError: self.device_qt_handler.signal_device_connect_failed.emit(self) return None except ModuleNotFoundError: LOGGER.error( 'Could not connect to KiPro because the module was not ' 'installed') return None
36 Возвращает wrapped
```

<a id="sym-2113251"></a>

## unresponsive_kipro::wrapped

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 23 · function

```
unresponsive_kipro::wrapped(self, *args, **kwargs)
```

AST · строки 23–34

```
24 Защищённый блок — try
25   Операция — from .thirdparty.aja.embedded.rest import kipro
26   Возвращает f(self, *args, **kwargs)
27   Обработчик исключения — except kipro.UnresponsiveTargetError
28     Вызывает self.device_qt_handler.signal_device_connect_failed.emit(self)
29     Возвращает None
30   Обработчик исключения — except ModuleNotFoundError
31     Вызывает LOGGER.error( 'Could not connect to KiPro because the module was not ' 'installed')
34     Возвращает None
```

<a id="sym-2113252"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 40 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 40–51

```
41 Записывает в self.setting_auto_play значение BoolSetting( "auto_play", "Auto Play After Stop", False)
44 Вызывает super().__init__(name, address, **kwargs)
46 Записывает в self.client значение None
48 Записывает в self._interval значение 0.1
49 Записывает в self._timeout значение 4
51 Записывает в self.repeat_function значение None
```

<a id="sym-2113253"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 53 · function

```
device_settings(self)
```

AST · строки 53–56

```
54 Записывает в settings значение super().device_settings()
55 Вызывает settings.append(self.setting_auto_play)
56 Возвращает settings
```

<a id="sym-2113254"></a>

## auto_play

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 59 · function

```
auto_play(self)
```

AST · строки 59–60

```
60 Возвращает self.setting_auto_play.get_value()
```

<a id="sym-2113255"></a>

## auto_play

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 63 · function

```
auto_play(self, value)
```

AST · строки 63–67

```
64 Если self.setting__auto_play.get_value() == value
65   Завершает вызов без значения
67 Вызывает self.setting_auto_play.update_value(value)
```

<a id="sym-2113256"></a>

## connect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 71 · function

```
connect_listener(self)
```

AST · строки 71–74

```
72 Записывает в self.client значение kipro.Client(f'http://{self.address}')
74 Записывает в self.status значение DeviceStatus.READY
```

<a id="sym-2113257"></a>

## disconnect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 76 · function

```
disconnect_listener(self)
```

AST · строки 76–78

```
77 Записывает в self.status значение DeviceStatus.DISCONNECTED
78 Записывает в self.client значение None
```

<a id="sym-2113258"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 81 · function

```
set_slate(self, value)
```

AST · строки 81–82

```
82 Вызывает self.client.setParameter('eParamID_CustomClipName', value)
```

<a id="sym-2113259"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 85 · function

```
set_take(self, value)
```

AST · строки 85–86

```
86 Вызывает self.client.setParameter('eParamID_CustomTake', value)
```

<a id="sym-2113260"></a>

## record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 89 · function

```
record_start(self, slate, take, description)
```

AST · строки 89–116

```
90 Если self.is_disconnected or not self.is_recording_device
91   Завершает вызов без значения
93 Вызывает self.set_media_state_for_record_play()
96 Вызывает self.set_slate(slate)
97 Вызывает self.set_take(take)
100 Записывает в self.device_recording значение recording.DeviceRecording()
101 Записывает в self.device_recording.device_name значение self.name
102 Записывает в self.device_recording.device_type значение self.device_type
106 Если self.repeat_function
107   Вызывает self.repeat_function.stop()
108   Записывает в self.repeat_function значение None
111 Записывает в self.repeat_function значение utils.RepeatFunction( self._interval, self._timeout, self.record)
113 Вызывает self.repeat_function.add_finish_callback( self.record_start_confirm, None)
115 Вызывает self.repeat_function.start( results_function=lambda results: results[-1] == 'Recording')
```

<a id="sym-2113261"></a>

## record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 119 · function

```
record_stop(self)
```

AST · строки 119–130

```
121 Если self.repeat_function
122   Вызывает self.repeat_function.stop()
123   Записывает в self.repeat_function значение None
125 Записывает в self.repeat_function значение utils.RepeatFunction( self._interval, self._timeout, self.stop)
127 Вызывает self.repeat_function.add_finish_callback( self.record_stop_confirm, self.timecode())
129 Вызывает self.repeat_function.start( results_function=lambda results: results[-1] == 'Idle')
```

<a id="sym-2113262"></a>

## record_stop_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 133 · function

```
record_stop_confirm(self, timecode, paths=None)
```

AST · строки 133–158

```
135 Защищённый блок — try
136   Записывает в clip_name значение self.client.getCurrentClipName()
137   Записывает в self.device_recording.paths значение [os.path.join('media/', clip_name)]
138   Записывает в self.device_recording.status значение recording.RecordingStatus.ON_DEVICE
139   Записывает в self.device_recording.timecode_out значение timecode
140   Обработчик исключения — except Exception as e
141     Вызывает LOGGER.error(f'{self.name}: record_stop_confirm error - {e}')
143 Если self.repeat_function
144   Вызывает self.repeat_function.stop()
145   Записывает в self.repeat_function значение None
147 Если self.auto_play
148   Записывает в self.repeat_function значение utils.RepeatFunction( self._interval, self._timeout, self.play)
150   Вызывает self.repeat_function.start( results_function=lambda results: results[-1] == 'Playing Forward')
158 Записывает в self.status значение DeviceStatus.READY
```

<a id="sym-2113263"></a>

## timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 161 · function

```
timecode(self)
```

AST · строки 161–167

```
162 Операция — """
    Figure out issues with timecode. When going into playback mode it will
    report the timecode for the playback and not reset to the current
    timecode until some time after start/stop occurs.
    """
167 Возвращает self.client.getTimecodeWithSynchronousCall()
```

<a id="sym-2113264"></a>

## play

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 170 · function

```
play(self)
```

AST · строки 170–177

```
171 Если self.is_disconnected
172   Завершает вызов без значения
174 Вызывает self.set_media_state_for_record_play()
175 Вызывает self.client.play()
177 Возвращает self.client.getTransporterState()
```

<a id="sym-2113265"></a>

## stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 180 · function

```
stop(self)
```

AST · строки 180–187

```
184 Вызывает self.set_media_state_for_record_play()
185 Вызывает self.client.stop()
187 Возвращает self.client.getTransporterState()
```

<a id="sym-2113266"></a>

## record

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 190 · function

```
record(self)
```

AST · строки 190–197

```
191 Если self.is_disconnected
192   Завершает вызов без значения
194 Вызывает self.set_media_state_for_record_play()
195 Вызывает self.client.record()
197 Возвращает self.client.getTransporterState()
```

<a id="sym-2113267"></a>

## fast_forward

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 200 · function

```
fast_forward(self)
```

AST · строки 200–207

```
201 Если self.is_disconnected
202   Завершает вызов без значения
204 Вызывает self.set_media_state_for_record_play()
205 Вызывает self.client.fastForward()
207 Возвращает self.client.getTransporterState()
```

<a id="sym-2113268"></a>

## fast_reverse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 210 · function

```
fast_reverse(self)
```

AST · строки 210–217

```
211 Если self.is_disconnected
212   Завершает вызов без значения
214 Вызывает self.set_media_state_for_record_play()
215 Вызывает self.client.fastReverse()
217 Возвращает self.client.getTransporterState()
```

<a id="sym-2113269"></a>

## set_media_state_for_record_play

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 220 · function

```
set_media_state_for_record_play(self)
```

AST · строки 220–229

```
221 Операция — """
    KiPro can be put into a state to download videos. When in this mode it
    will no longer accept Record or Play functions. This function makes
    sure the state is set back to accept record/play.
    """
226 Записывает в _, description значение self.client.getParameter('eParamID_MediaState')
228 Если description == 'Data - LAN'
229   Вызывает self.client.setParameter('eParamID_MediaState', 0)
```

<a id="sym-2113270"></a>

## transport_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 237 · function

```
transport_file(self, device_path, output_dir)
```

AST · строки 237–244

```
238 Вызывает self.client.setParameter('eParamID_MediaState', 1)
240 Записывает в device_path значение f'http://{self.address}/{device_path}'
241 Записывает в output_path значение os.path.join(output_dir, os.path.basename(device_path))
244 Вызывает utils.download_file(device_path, output_path)
```

<a id="sym-2113271"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 251 · function

```
__init__(self, name, device_hash, address, icons, parent=None)
```

AST · строки 251–252

```
252 Вызывает super().__init__(name, device_hash, address, icons, parent=parent)
```

<a id="sym-2113272"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 254 · function

```
_add_control_buttons(self)
```

AST · строки 254–291

```
255 Вызывает super()._add_control_buttons()
258 Записывает в self.play_button значение self.add_control_button( ':/icons/images/icon_play.png', icon_hover=':/icons/images/icon_play_hover.png', icon_disabled=':/icons/images/icon_play_disabled.png', icon_on=':/icons/images/icon_play.png', icon_hover_on=':/icons/images/icon_play_hover.png', icon_disabled_on=':/icons/images/icon_play_disabled.png', tool_tip='Connect/Disconnect from listener')
267 Вызывает self.play_button.clicked.connect(self.play_button_clicked)
270 Записывает в self.stop_button значение self.add_control_button( ':/icons/images/icon_stop.png', icon_hover=':/icons/images/icon_stop_hover.png', icon_disabled=':/icons/images/icon_stop_disabled.png', icon_on=':/icons/images/icon_stop.png', icon_hover_on=':/icons/images/icon_stop_hover.png', icon_disabled_on=':/icons/images/icon_stop_disabled.png', tool_tip='Connect/Disconnect from listener')
279 Вызывает self.stop_button.clicked.connect(self.stop_button_clicked)
282 Записывает в self.connect_button значение self.add_control_button( ':/icons/images/icon_connect.png', icon_hover=':/icons/images/icon_connect_hover.png', icon_disabled=':/icons/images/icon_connect_disabled.png', icon_on=':/icons/images/icon_connected.png', icon_hover_on=':/icons/images/icon_connected_hover.png', icon_disabled_on=':/icons/images/icon_connected_disabled.png', tool_tip='Connect/Disconnect from listener')
291 Вызывает self.connect_button.clicked.connect(self.connect_button_clicked)
```

<a id="sym-2113273"></a>

## update_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 293 · function

```
update_status(self, status, previous_status, device=None)
```

AST · строки 293–301

```
294 Вызывает super().update_status(status, previous_status, device)
296 Если status in {DeviceStatus.DISCONNECTED, DeviceStatus.CONNECTING}
297   Вызывает self.play_button.setDisabled(True)
298   Вызывает self.stop_button.setDisabled(True)
299 Иначе, если status >= DeviceStatus.CLOSED
300   Вызывает self.play_button.setDisabled(False)
301   Вызывает self.stop_button.setDisabled(False)
```

<a id="sym-2113274"></a>

## connect_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 303 · function

```
connect_button_clicked(self)
```

AST · строки 303–307

```
304 Если self.connect_button.isChecked()
305   Вызывает self._connect()
306 Иначе
307   Вызывает self._disconnect()
```

<a id="sym-2113275"></a>

## play_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 309 · function

```
play_button_clicked(self)
```

AST · строки 309–310

```
310 Вызывает self.signal_device_widget_play.emit(self)
```

<a id="sym-2113276"></a>

## stop_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 312 · function

```
stop_button_clicked(self)
```

AST · строки 312–313

```
313 Вызывает self.signal_device_widget_stop.emit(self)
```

<a id="sym-2113277"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 315 · function

```
_connect(self)
```

AST · строки 315–320

```
317 Вызывает self.connect_button.setChecked(True)
320 Вызывает self.signal_device_widget_connect.emit(self)
```

<a id="sym-2113278"></a>

## _disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/plugin_kipro.py, строка 322 · function

```
_disconnect(self)
```

AST · строки 322–327

```
324 Вызывает self.connect_button.setChecked(False)
327 Вызывает self.signal_device_widget_disconnect.emit(self)
```

<a id="sym-2113279"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 21 · function

```
__str__(self)
```

AST · строки 21–22

```
22 Возвращает "Unsupported firmware version."
```

<a id="sym-2113280"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 26 · function

```
__str__(self)
```

AST · строки 26–27

```
27 Возвращает "Target device failed to respond."
```

<a id="sym-2113281"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 50 · function

```
__init__(self, url, supportedFirmwareVersion, versionParam, cacheRawParameters=True)
```

AST · строки 50–70

```
51 Записывает в self.url значение url
52 Записывает в self.version_param значение versionParam
53 Защищённый блок — try
54   Записывает в self.firmwareVersion значение self.__getFirmwareVersion(versionParam)
55   Обработчик исключения — except IOError as e
56     Вызывает print("IOError trying to communicate with target in BaseClient constructor")
57     Вызывает print(e)
58     Выбрасывает исключение — raise UnresponsiveTargetError
59   Обработчик исключения — except Exception as e
60     Вызывает print("Error trying to communicate with target in BaseClient constructor")
61     Вызывает print(e)
62     Выбрасывает исключение — raise UnresponsiveTargetError
64 Если self.firmwareVersion < self.encodeVersion(supportedFirmwareVersion)
65   Вызывает print(("Version must be at least " + supportedFirmwareVersion + "; your version is " + self.decodeVersion(self.firmwareVersion)))
66   Выбрасывает исключение — raise UnsupportedFirmwareVersionError(self.decodeVersion(self.firmwareVersion) + " < " + supportedFirmwareVersion)
68 Записывает в self.rawParametersCache значение None
69 Если cacheRawParameters
70   Вызывает self.getRawParameters()
```

<a id="sym-2113282"></a>

## __getFirmwareVersion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 72 · function

```
__getFirmwareVersion(self, version_param)
```

AST · строки 72–81

```
73 Операция — """
    Internal (private) call for getting current firmware version.
    Only used by  __init__.
    """
77 Записывает в version значение 0
78 Записывает в (httpcode, response) значение self.getParameter(version_param)
79 Если httpcode == self.__success
80   Записывает в version значение int(response)
81 Возвращает version
```

<a id="sym-2113283"></a>

## setParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 83 · function

```
setParameter(self, param_id, value)
```

AST · строки 83–100

```
84 Операция — """ Set a single parameter value. """
85 Записывает в result значение (None, "")
86 Записывает в f значение None
87 Записывает в data значение { 'action': 'set', 'paramid': param_id, 'value' : value, }
92 Записывает в noway значение self.url + '/config?' + urllib.parse.urlencode(data)
93 Защищённый блок — try
94   Записывает в f значение urllib.request.urlopen(noway)
95   Записывает в result значение (f.getcode(), f.read())
96   Обработчик исключения — except
97     Выбрасывает исключение — raise
98 else
99   Вызывает f.close()
100 Возвращает result
```

<a id="sym-2113284"></a>

## getRawParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 102 · function

```
getRawParameter(self, param_id)
```

AST · строки 102–121

```
103 Операция — """ Returns (http error code, a json string containing all the information about the param including its current value) """
104 Записывает в result значение (None, "")
105 Записывает в f значение None
107 Защищённый блок — try
108   Записывает в req значение urllib.request.Request(url=self.url + '/options?' + param_id)
109   Записывает в f значение urllib.request.urlopen(req, timeout=5)
110   Записывает в result значение (f.getcode(), f.read())
111   Вызывает f.close()
112   Обработчик исключения — except urllib.error.URLError as e
113     Вызывает print("Error in getRawParameter()")
114     Вызывает print(e)
115     Выбрасывает исключение — raise UnresponsiveTargetError("There was an error: %r" % e)
116   Обработчик исключения — except
117     Если f is not None
118       Вызывает f.close()
119     Выбрасывает исключение — raise
121 Возвращает result
```

<a id="sym-2113285"></a>

## getParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 123 · function

```
getParameter(self, param_id)
```

AST · строки 123–132

```
124 Операция — """ 
    Returns a 2-tuple: (the http error code, the value of the param_id
    - or an empty string if none or not found). 
    """
128 Записывает в (code, response) значение self.getRawParameter(param_id)
129 Записывает в result значение (code, "")
130 Если code == self.__success
131   Записывает в result значение (code, (self.getSelected(response))['text'])
132 Возвращает result
```

<a id="sym-2113286"></a>

## cleanResponse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 134 · function

```
cleanResponse(self, response)
```

AST · строки 134–142

```
135 Операция — """
    This deals with some historical peculiarities in Ki-Pro JSON formatting.
    """
138 Записывает в p значение re.compile('([a-zA-Z_]+):')
139 Записывает в joined значение "".join(response.splitlines())
140 Записывает в stripped значение joined.strip(';')
141 Записывает в cleaned значение p.sub(r'"\1":', stripped)
142 Возвращает cleaned
```

<a id="sym-2113287"></a>

## asPython

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 144 · function

```
asPython(self, response)
```

AST · строки 144–156

```
145 Операция — """
    Convert a Ki-Pro response into a python object
    (usually an array of dictionaries depending on the json).
    """
149 Записывает в result значение None
151 Записывает в response значение response.decode("utf-8")
152 Защищённый блок — try
153   Записывает в result значение json.loads(response)
154   Обработчик исключения — except
155     Записывает в result значение json.loads(self.cleanResponse(response))
156 Возвращает result
```

<a id="sym-2113288"></a>

## getSelected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 158 · function

```
getSelected(self, response)
```

AST · строки 158–172

```
159 Операция — """
    The JSON returned is a list of all possible values for enum parameters with 
    the current value marked as selected. Integer and string parameters
    are returned in the same way with just one entry in the list.
    Return the selected value entry in the list.
    """
165 Записывает в result значение None
166 Записывает в options значение self.asPython(response)
167 Цикл — for option in options
168   Если "selected" in option
169     Если option["selected"] == "true"
170       Записывает в result значение option
171       Выходит из ближайшего цикла или switch — break
172 Возвращает result
```

<a id="sym-2113289"></a>

## decodeVersion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 174 · function

```
decodeVersion(self, versionBits)
```

AST · строки 174–182

```
175 Операция — """
    The version is reported as a 32 bit integer.
    Returns a human readable version number decode this into four dotted octets.
    """
179 Записывает в version значение "Error translating version bits"
180 Записывает в v значение versionBits
181 Записывает в version значение "%d.%d.%d.%d" % ((v & 0xFF000000) >> 24, (v & 0x00FF0000) >> 16, (v & 0x0000FF00) >> 8, v & 0x000000FF)
182 Возвращает version
```

<a id="sym-2113290"></a>

## encodeVersion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 184 · function

```
encodeVersion(self, versionString)
```

AST · строки 184–200

```
185 Операция — """
    Converts a dotted string version number to an integer suitable for matching to 
    the version number returned by the API.
    """
189 Записывает в version значение 0
190 Записывает в elements значение versionString.split('.')
191 Записывает в length значение len(elements)
192 Если length > 0
193   Записывает в version значение int(elements[0]) << 24
194 Если length > 1
195   Обновляет version операцией += с int(elements[1]) << 16
196 Если length > 2
197   Обновляет version операцией += с int(elements[2]) << 8
198 Если length > 3
199   Обновляет version операцией += с int(elements[3])
200 Возвращает version
```

<a id="sym-2113291"></a>

## waitForConfigEvents

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 202 · function

```
waitForConfigEvents(self, connectionid=None)
```

AST · строки 202–211

```
203 Операция — """
    This is primarily used to get timecode.
    """
206 Записывает в events_stream значение urllib.request.urlopen(self.url + "/json?action=wait_for_config_events&configid=0&connectionid=%s" % connectionid, timeout=5)
207 Если (events_stream.getcode() == self.__success)
208   Записывает в events_json значение events_stream.read()
209   Записывает в events значение json.loads( events_json )
210   Возвращает events
211 Возвращает None
```

<a id="sym-2113292"></a>

## connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 213 · function

```
connect(self)
```

AST · строки 213–222

```
214 Операция — """
    This is only used for listening for event streams (primarily timecode).
    """
217 Записывает в result значение None
218 Записывает в connect_stream значение urllib.request.urlopen(self.url + "/json?action=connect&configid=0", timeout=5)
219 Если (connect_stream.getcode() == self.__success)
220   Записывает в connect_json значение connect_stream.read()
221   Записывает в result значение json.loads( connect_json )
222 Возвращает result['connectionid']
```

<a id="sym-2113293"></a>

## getFirmwareVersion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 224 · function

```
getFirmwareVersion(self)
```

AST · строки 224–226

```
225 Операция — """ Convenience method for getting the current firmware version. """
226 Возвращает self.decodeVersion(self.firmwareVersion)
```

<a id="sym-2113294"></a>

## getRawParameters

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 228 · function

```
getRawParameters(self, cacheRawParameters=True)
```

AST · строки 228–257

```
229 Операция — """
    Get everything the Ki-Pro knows about all parameters.
    This is list will be cached unless cacheRawParameters is set to false ("not recommended") so treat this
    as a stale list of available parameters and valid settings. Things that won't change at runtime.
    See getParameter() for current state of individual parameters.
    """
235 Записывает в rawParams значение []
236 Если not self.rawParametersCache is None
237   Записывает в rawParams значение self.rawParametersCache
238 Иначе
239   Записывает в response значение []
240   Записывает в f значение None
241   Защищённый блок — try
242     Записывает в f значение urllib.request.urlopen(self.url + '/descriptors?paramid=*', timeout=30)
243     Записывает в response значение (f.getcode(), f.read())
244     Вызывает f.close()
245     Обработчик исключения — except
246       Если f is not None
247         Вызывает f.close()
248       Выбрасывает исключение — raise
250   Если response[0] == self.__success
251     Защищённый блок — try
252       Записывает в rawParams значение self.asPython(response[1])
253       Записывает в self.rawParametersCache значение rawParams
254       Обработчик исключения — except
255         Вызывает print("Could not parse param list!")
256         Выбрасывает исключение — raise
257 Возвращает rawParams
```

<a id="sym-2113295"></a>

## getReadableParameters

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 259 · function

```
getReadableParameters(self)
```

AST · строки 259–277

```
260 Операция — """
    Get all parameters and their descriptions.
    This is list may be cached and so should be treated as stale.
    See getParameter() for current state
    """
265 Записывает в params значение []
266 Записывает в rawParams значение self.getRawParameters()
267 Записывает в filteredParams значение []
268 Цикл — for param in rawParams
269   Записывает в param_id значение param['param_id']
270   Записывает в description значение "description missing"
271   Записывает в attributes значение param['string_attributes']
272   Цикл — for attribute in attributes
273     Если 'name' in attribute and attribute['name'] == 'description'
274       Записывает в description значение attribute['value']
275       Выходит из ближайшего цикла или switch — break
276   Вызывает params.append({param_id: description})
277 Возвращает params
```

<a id="sym-2113296"></a>

## getWriteableParameters

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 279 · function

```
getWriteableParameters(self)
```

AST · строки 279–303

```
280 Операция — """
    Returns a list of dictionaries containing all of the params which are available for writing.
    The key value is the param_id used for requests and the value is the description if any.
    This is list may be cached and so should be treated as stale.
    See getParameter() for current state
    """
286 Записывает в params значение []
287 Записывает в rawParams значение self.getRawParameters()
289 Записывает в filteredParams значение []
290 Цикл — for param in rawParams
291   Если not 'readonly' in param
292     Вызывает filteredParams.append(param)
294 Цикл — for param in filteredParams
295   Записывает в param_id значение param['param_id']
296   Записывает в description значение "description missing"
297   Записывает в attributes значение param['string_attributes']
298   Цикл — for attribute in attributes
299     Если 'name' in attribute and attribute['name'] == 'description'
300       Записывает в description значение attribute['value']
301       Выходит из ближайшего цикла или switch — break
302   Вызывает params.append({param_id: description})
303 Возвращает params
```

<a id="sym-2113297"></a>

## getValidSettingsForParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 305 · function

```
getValidSettingsForParameter(self, param_id)
```

AST · строки 305–315

```
306 Операция — """
    Returns a list of
    """
309 Записывает в settings значение []
310 Записывает в (code, response) значение self.getRawParameter(param_id)
311 Если code == self.__success
312   Записывает в stuff значение self.asPython(response)
313   Цикл — for thing in stuff
314     Вызывает settings.append((thing['value'],thing['text']))
315 Возвращает settings
```

<a id="sym-2113298"></a>

## getSystemName

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 317 · function

```
getSystemName(self)
```

AST · строки 317–321

```
318 Операция — """ Returns the human readable-system name. """
319 Записывает в (code, response) значение self.getParameter('eParamID_SysName')
320 Если code == self.__success
321   Возвращает response
```

<a id="sym-2113299"></a>

## is_alive

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 323 · function

```
is_alive(self)
```

AST · строки 323–343

```
324 Операция — '''
    is_alive() will return True if the AJA device can be contacted.
    This function is useful for determining whether a device has completely booted.
    '''
328 Записывает в has_a_pulse значение False
329 Защищённый блок — try: # Ask for an arbitrary param value, and see if we get it. # Note: using getFirmwareVersion() doesn't work here, because it caches the value.
332   Записывает в (code, response) значение self.getParameter(self.version_param)
333   Записывает в version_string значение 'N/A'
334   Если (code == self.__success)
335     Записывает в version_string значение response
336     Записывает в has_a_pulse значение True
337   Иначе
338     Вызывает print(('Error code ' + code + ' from getParameter(' + self.version_param + ')'))
339   Обработчик исключения — except Exception as e: #print(e) # This print is not always welcome...
341     Операция — pass
342 finally
343   Возвращает has_a_pulse
```

<a id="sym-2113300"></a>

## getFreshFirmwareVersion

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/base.py, строка 345 · function

```
getFreshFirmwareVersion(self)
```

AST · строки 345–357

```
346 Операция — """ Goes back to the config to get the actual current firmware version. 
        (Shows changed version number if Software Update has happened) """
348 Записывает в (code, response) значение self.getParameter(self.version_param)
349 Записывает в version_string значение 'N/A'
350 Если code == self.__success
351   Записывает в freshFirmwareVersion значение int(response)
355   Записывает в versionString значение self.decodeVersion(freshFirmwareVersion)
357 Возвращает versionString
```

<a id="sym-2113301"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 61 · function

```
__init__(self, url, cacheRawParameters=True)
```

AST · строки 61–77

```
62 Защищённый блок — try
63   Вызывает BaseClient.__init__(self, url=url, supportedFirmwareVersion = "1.0.0.0", versionParam = "eParamID_SoftwareVersion", cacheRawParameters=cacheRawParameters)
68   Обработчик исключения — except UnsupportedFirmwareVersionError
69     Вызывает print("UnsupportedFirmwareVersionError")
70     Выбрасывает исключение — raise UnsupportedFirmwareVersionError
71   Обработчик исключения — except UnresponsiveTargetError
72     Вызывает print("UnresponsiveTargetError in FS2 Client constructor")
73     Выбрасывает исключение — raise UnresponsiveTargetError
74   Обработчик исключения — except Exception as e
75     Вызывает print("Error in Client constructor")
76     Вызывает print(e)
77     Выбрасывает исключение — raise UnresponsiveTargetError
```

<a id="sym-2113302"></a>

## setParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 79 · function

```
setParameter(self, param, value)
```

AST · строки 79–93

```
80 Операция — """ Set a single parameter value. """
81 Записывает в result значение (None, "")
82 Записывает в f значение None
83 Записывает в params значение urllib.parse.urlencode({'paramName':param, 'newValue' : value})
84 Защищённый блок — try
85   Записывает в f значение urllib.request.urlopen(self.url + '/config', params, timeout=5)
86   Записывает в result значение (f.getcode(), f.read())
87   Вызывает f.close()
88   Обработчик исключения — except
89     Если f is not None
90       Вызывает f.close()
91     Выбрасывает исключение — raise UnresponsiveTargetError
93 Возвращает result
```

<a id="sym-2113303"></a>

## getRawParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 95 · function

```
getRawParameter(self, param_id)
```

AST · строки 95–111

```
96 Операция — """ Returns (http error code, a json string containing all the information about the param including its current value) """
97 Записывает в result значение (None, "")
98 Записывает в f значение None
99 Защищённый блок — try
100   Записывает в f значение urllib.request.urlopen(self.url + '/config?action=get&paramid=' + param_id, timeout=5)
101   Записывает в result значение (f.getcode(), f.read())
102   Вызывает f.close()
104   Обработчик исключения — except: #A Target device did not respond... perhaps it's powered off, or param_id is invalid?
106     Если f is not None
107       Вызывает f.close()
109     Выбрасывает исключение — raise UnresponsiveTargetError
111 Возвращает result
```

<a id="sym-2113304"></a>

## getValue

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 113 · function

```
getValue(self, response)
```

AST · строки 113–121

```
114 Операция — """
    ?
    """
117 Записывает в result значение None
118 Записывает в options значение self.asPython(response)
119 Записывает в result значение options["value"]
121 Возвращает result
```

<a id="sym-2113305"></a>

## getParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 123 · function

```
getParameter(self, param_id)
```

AST · строки 123–142

```
124 Операция — """ Returns (the http error code, the value of the param_id or an empty string if none or not found). """
125 Защищённый блок — try
126   Записывает в (code, response) значение self.getRawParameter(param_id)
127   Записывает в result значение (code, "")
128   Если code == self.__success
130     Записывает в response_value значение self.getValue(response)
131     Записывает в result значение (code, response_value)
132   Иначе
133     Вызывает print(('getParameter(' + param_id + ') failed;  http code = ' + str(code)))
136   Обработчик исключения — except UnresponsiveTargetError
137     Выбрасывает исключение — raise UnresponsiveTargetError
138   Обработчик исключения — except
139     Вызывает print("exception in getParameter()")
140     Выбрасывает исключение — raise
142 Возвращает result
```

<a id="sym-2113306"></a>

## usage

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 145 · function

```
usage()
```

AST · строки 145–146

```
146 Вызывает print(__doc__)
```

<a id="sym-2113307"></a>

## demo

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 148 · function

```
demo(url)
```

AST · строки 148–183

```
149 Операция — """ Demonstrates how to use the client and grabs some useful information. """
150 Записывает в client значение Client(url)
152 Вызывает print("Beginning demo. Pausing between actions for readability.")
154 Операция — from time import sleep
155 Вызывает sleep (2)
157 Вызывает print("Current firmware version is: ", client.getFirmwareVersion())
159 Вызывает sleep(2)
161 Вызывает print()
162 Вызывает print("These are all the parameters which are visible to the API")
163 Вызывает print()
165 Вызывает sleep(2)
167 Записывает в readableParameters значение client.getReadableParameters()
168 Цикл — for param in readableParameters
169   Цикл — for param_id, description in list(param.items())
170     Вызывает print("%s: %s" % (param_id, description))
172 Вызывает sleep(2)
174 Вызывает print()
175 Вызывает print("These are all of the parameters which can possibly be set.")
176 Вызывает print()
178 Вызывает sleep(2)
180 Записывает в writeableParams значение client.getWriteableParameters()
181 Цикл — for param in writeableParams
182   Цикл — for param_id, description in list(param.items())
183     Вызывает print("%s: %s" % (param_id, description))
```

<a id="sym-2113308"></a>

## main

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/fs2.py, строка 186 · function

```
main(argv)
```

AST · строки 186–206

```
187 Защищённый блок — try
188   Записывает в opts, args значение getopt.getopt(argv, "u:h", ["url=", "help"])
189   Обработчик исключения — except getopt.GetoptError
190     Вызывает usage()
191     Вызывает sys.exit(2)
193 Записывает в url значение None
195 Цикл — for opt, arg in opts
196   Если opt in ("-h", "--help")
197     Вызывает usage()
198     Вызывает sys.exit()
199   Иначе, если opt in ("-u", "--url")
200     Записывает в url значение arg
202   Если url is None
203     Вызывает usage()
204     Вызывает sys.exit()
205   Иначе
206     Вызывает demo(url)
```

<a id="sym-2113309"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 61 · function

```
__init__(self, url, cacheRawParameters=True)
```

AST · строки 61–78

```
62 Защищённый блок — try
63   Вызывает BaseClient.__init__(self, url=url, supportedFirmwareVersion = "3.0.0", versionParam = "eParamID_SWVersion", cacheRawParameters=cacheRawParameters)
68   Обработчик исключения — except UnsupportedFirmwareVersionError
69     Вызывает print("UnsupportedFirmwareVersionError")
70     Выбрасывает исключение — raise UnsupportedFirmwareVersionError
71   Обработчик исключения — except UnresponsiveTargetError as e
72     Вызывает print("UnresponsiveTargetError in kipro Client constructor")
73     Вызывает print(e)
74     Выбрасывает исключение — raise UnresponsiveTargetError
75   Обработчик исключения — except Exception as e
76     Вызывает print("Error in Client constructor")
77     Вызывает print(e)
78     Выбрасывает исключение — raise UnresponsiveTargetError
```

<a id="sym-2113310"></a>

## getTimecodeWithSynchronousCall

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 80 · function

```
getTimecodeWithSynchronousCall(self)
```

AST · строки 80–97

```
81 Операция — """
    Get the current timecode value. Most aplications will want to connect() then run wait_for_config_events in a while()
    loop in its own thread. See TimecodeListener for a convenient way to do that.
    WARNING: This call can take a long time. It will not return until timecode changes or is updated with the same
    value (like when stop is pressed).
    """
87 Записывает в connection значение self.connect()
88 Записывает в timecode значение None
89 Записывает в done значение False
90 Цикл с условием — while not done
91   Записывает в events значение self.waitForConfigEvents(connection)
92   Цикл — for event in events
93     Если (event["param_id"] == "eParamID_DisplayTimecode")
94       Записывает в timecode значение event["str_value"]
95       Записывает в done значение True
96       Выходит из ближайшего цикла или switch — break
97 Возвращает timecode
```

<a id="sym-2113311"></a>

## getTransporterState

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 99 · function

```
getTransporterState(self)
```

AST · строки 99–109

```
100 Операция — """
    Convenience method for getting the current transporter state.
    Returns (state_value, human_readable_string)
    """
104 Записывает в (httpcode, response) значение self.getRawParameter("eParamID_TransportState")
105 Записывает в result значение ("","")
106 Если httpcode == self.__success
107   Записывает в selected значение self.getSelected(response)
108   Записывает в result значение (int(selected['value']), selected['text'])
109 Возвращает result
```

<a id="sym-2113312"></a>

## sendTransportCommandByDescription

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 112 · function

```
sendTransportCommandByDescription(self, term)
```

AST · строки 112–124

```
113 Операция — """
    Compares term to the descriptions of valid transport commands sends that command if found.
    """
116 Записывает в settings значение self.getValidSettingsForParameter("eParamID_TransportCommand")
117 Записывает в recordValue значение 0
118 Цикл — for (value, description) in settings
119   Если term == description
120     Записывает в recordValue значение value
121     Выходит из ближайшего цикла или switch — break
122 Записывает в (httpcode, response) значение self.setParameter("eParamID_TransportCommand", recordValue)
123 Если httpcode == self.__success
124   Записывает в selected значение self.getSelected(response)
```

<a id="sym-2113313"></a>

## stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 126 · function

```
stop(self)
```

AST · строки 126–130

```
127 Операция — """
    Stop a record or pause playback (send twice to stop playback)
    """
130 Вызывает self.sendTransportCommandByDescription('Stop Command')
```

<a id="sym-2113314"></a>

## record

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 132 · function

```
record(self)
```

AST · строки 132–136

```
133 Операция — """
    Convenience method to start the Transporter recording.
    """
136 Вызывает self.sendTransportCommandByDescription("Record Command")
```

<a id="sym-2113315"></a>

## play

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 138 · function

```
play(self)
```

AST · строки 138–142

```
139 Операция — """
    Convenience method to start playback.
    """
142 Вызывает self.sendTransportCommandByDescription("Play Command")
```

<a id="sym-2113316"></a>

## playReverse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 144 · function

```
playReverse(self)
```

AST · строки 144–148

```
145 Операция — """
    Convenience method to playback in reverse.
    """
148 Вызывает self.sendTransportCommandByDescription("Play Reverse Command")
```

<a id="sym-2113317"></a>

## nextClip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 150 · function

```
nextClip(self)
```

AST · строки 150–154

```
151 Операция — """
    Go to the next clip in the current playlist.
    """
154 Вызывает self.sendTransportCommandByDescription("Next Clip")
```

<a id="sym-2113318"></a>

## previousClip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 156 · function

```
previousClip(self)
```

AST · строки 156–160

```
157 Операция — """
    Go to the previous clip in the current playlist.
    """
160 Вызывает self.sendTransportCommandByDescription("Previous Clip")
```

<a id="sym-2113319"></a>

## fastForward

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 162 · function

```
fastForward(self)
```

AST · строки 162–166

```
163 Операция — """
    Advance quickly while playing.
    """
166 Вызывает self.sendTransportCommandByDescription("Fast Forward")
```

<a id="sym-2113320"></a>

## fastReverse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 168 · function

```
fastReverse(self)
```

AST · строки 168–172

```
169 Операция — """
    Playing in reverse quickly.
    """
172 Вызывает self.sendTransportCommandByDescription("Fast Reverse")
```

<a id="sym-2113321"></a>

## singleStepForward

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 174 · function

```
singleStepForward(self)
```

AST · строки 174–178

```
175 Операция — """
    Move one frame forward.
    """
178 Вызывает self.sendTransportCommandByDescription("Single Step Forward")
```

<a id="sym-2113322"></a>

## singleStepReverse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 180 · function

```
singleStepReverse(self)
```

AST · строки 180–184

```
181 Операция — """
    Move one frame backward.
    """
184 Вызывает self.sendTransportCommandByDescription("Single Step Reverse")
```

<a id="sym-2113323"></a>

## getPlaylists

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 186 · function

```
getPlaylists(self)
```

AST · строки 186–209

```
187 Операция — """
    Get the current playlists.
    """
190 Записывает в code значение 0
191 Записывает в response значение ""
192 Записывает в f значение None
193 Защищённый блок — try
194   Записывает в f значение urllib.request.urlopen(self.url + '/clips?action=get_playlists', timeout=5)
195   Записывает в (code, response) значение (f.getcode(), f.read())
196   Вызывает f.close()
197   Обработчик исключения — except
198     Если f is not None
199       Вызывает f.close()
200     Выбрасывает исключение — raise
202 Записывает в playlists значение []
203 Если code == self.__success
204   Записывает в top значение self.asPython(response)
205   Записывает в entries значение top["playlists"]
206   Цикл — for entry in entries
207     Вызывает playlists.append(entry['playlist'])
209 Возвращает playlists
```

<a id="sym-2113324"></a>

## getCurrentClipName

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 211 · function

```
getCurrentClipName(self)
```

AST · строки 211–218

```
212 Операция — """ Convenience method to get the current clip. """
213 Записывает в result значение ""
214 Записывает в (code, response) значение self.getParameter('eParamID_CurrentClip')
215 Если code == self.__success
216   Записывает в result значение response
218 Возвращает result
```

<a id="sym-2113325"></a>

## goToClip

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 220 · function

```
goToClip(self, clipName)
```

AST · строки 220–222

```
221 Операция — """ This selects a clip as the current clip."""
222 Вызывает self.setParameter('eParamID_GoToClip', clipName)
```

<a id="sym-2113326"></a>

## cueToTimecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 224 · function

```
cueToTimecode(self, timecode)
```

AST · строки 224–230

```
225 Операция — """
    Cue to the supplied timecode in the current clip.
    Warning: Wraps if you use a timecode beyond the end of the clip.
    """
229 Вызывает self.setParameter('eParamID_CueToTimecode', timecode)
230 Вызывает self.sendTransportCommandByDescription("Cue")
```

<a id="sym-2113327"></a>

## usage

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 233 · function

```
usage()
```

AST · строки 233–234

```
234 Вызывает print(__doc__)
```

<a id="sym-2113328"></a>

## demo

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 236 · function

```
demo(url)
```

AST · строки 236–282

```
237 Операция — """ Demonstrates how to use the client and grabs some useful information. """
238 Записывает в client значение Client(url)
240 Вызывает print("Beginning demo. Pausing between actions for readability.")
242 Операция — from time import sleep
243 Вызывает sleep (2)
245 Вызывает print(("Current firmware version is: ", client.getFirmwareVersion()))
247 Вызывает sleep(2)
249 Записывает в (value, description) значение client.getTransporterState()
250 Вызывает print(("The current transporter state is: ", description))
252 Вызывает sleep(2)
254 Вызывает print("These are all the parameters which are visible to the API")
256 Вызывает sleep(2)
258 Записывает в readableParameters значение client.getReadableParameters()
259 Цикл — for param in readableParameters
260   Цикл — for param_id, description in list(param.items())
261     Вызывает print(("%s: %s" % (param_id, description)))
263 Вызывает sleep(2)
265 Вызывает print("These are all of the parameters which can possibly be set.")
267 Вызывает sleep(2)
269 Записывает в writeableParams значение client.getWriteableParameters()
270 Цикл — for param in writeableParams
271   Цикл — for param_id, description in list(param.items())
272     Вызывает print(("%s: %s" % (param_id, description)))
274 Вызывает sleep(2)
276 Вызывает print("Valid settings for the eParamID_TransportCommand parameter:")
278 Вызывает sleep(2)
280 Записывает в settings значение client.getValidSettingsForParameter('eParamID_TransportCommand')
281 Цикл — for (value, description) in settings
282   Вызывает print(('  a value of %s means "%s"' % (value, description)))
```

<a id="sym-2113329"></a>

## main

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 308 · function

```
main(argv)
```

AST · строки 308–328

```
309 Защищённый блок — try
310   Записывает в opts, args значение getopt.getopt(argv, "u:h", ["url=", "help"])
311   Обработчик исключения — except getopt.GetoptError
312     Вызывает usage()
313     Вызывает sys.exit(2)
315 Записывает в url значение None
317 Цикл — for opt, arg in opts
318   Если opt in ("-h", "--help")
319     Вызывает usage()
320     Вызывает sys.exit()
321   Иначе, если opt in ("-u", "--url")
322     Записывает в url значение arg
324   Если url is None
325     Вызывает usage()
326     Вызывает sys.exit()
327   Иначе
328     Вызывает demo(url)
```

<a id="sym-2113330"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 350 · function

```
__init__(self, url)
```

AST · строки 350–359

```
351 Операция — """
    Create a TimecodeListener.
    Use start() to start it listening.
    """
355 Вызывает super(TimecodeListener, self).__init__()
356 Записывает в self.url значение url
357 Записывает в self.__timecode значение ""
358 Записывает в self.__stop значение False
359 Записывает в self.__lock значение threading.RLock()
```

<a id="sym-2113331"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 361 · function

```
run(self)
```

AST · строки 361–373

```
362 Записывает в c значение Client(self.url)
363 Записывает в connection значение c.connect()
364 Если connection
365   Цикл с условием — while not self.__stop
366     Записывает в events значение c.waitForConfigEvents(connection)
367     Цикл — for event in events
368       Если (event["param_id"] == "eParamID_DisplayTimecode")
369         Вызывает self.__setTimecode(event["str_value"])
370         Выходит из ближайшего цикла или switch — break
371   Вызывает print("Listener stopping.")
372 Иначе
373   Вызывает print(("Failed to connect to", self.url))
```

<a id="sym-2113332"></a>

## stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 375 · function

```
stop(self)
```

AST · строки 375–377

```
376 Операция — """ Tell the listener to stop listening and the thread to exit. """
377 Записывает в self.__stop значение True
```

<a id="sym-2113333"></a>

## __setTimecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 379 · function

```
__setTimecode(self, timecode)
```

AST · строки 379–382

```
380 Операция — """ Threadsafe. """
381 В контексте — with self.__lock
382   Записывает в self.__timecode значение timecode
```

<a id="sym-2113334"></a>

## getTimecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kipro.py, строка 384 · function

```
getTimecode(self)
```

AST · строки 384–387

```
385 Операция — """ Thread safe. """
386 В контексте — with self.__lock
387   Возвращает self.__timecode
```

<a id="sym-2113335"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 61 · function

```
__init__(self, url, cacheRawParameters=True)
```

AST · строки 61–76

```
62 Защищённый блок — try
63   Вызывает BaseClient.__init__(self, url=url, supportedFirmwareVersion = "1.0.0.0", versionParam = "eParamID_SWVersion", cacheRawParameters=cacheRawParameters)
68   Обработчик исключения — except UnsupportedFirmwareVersionError
69     Вызывает print("UnsupportedFirmwareVersionError")
70     Выбрасывает исключение — raise UnsupportedFirmwareVersionError
71   Обработчик исключения — except UnresponsiveTargetError
72     Вызывает print("UnresponsiveTargetError in kipro Client constructor")
73     Выбрасывает исключение — raise UnresponsiveTargetError
74   Обработчик исключения — except
75     Вызывает print("Error in Client constructor")
76     Выбрасывает исключение — raise UnresponsiveTargetError
```

<a id="sym-2113336"></a>

## setParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 78 · function

```
setParameter(self, param, value)
```

AST · строки 78–92

```
79 Операция — """ Set a single parameter value. """
80 Записывает в result значение (None, "")
81 Записывает в f значение None
82 Записывает в params значение urllib.parse.urlencode({'paramName':param, 'newValue' : value})
83 Защищённый блок — try
84   Записывает в f значение urllib.request.urlopen(self.url + '/config', params, timeout=5)
85   Записывает в result значение (f.getcode(), f.read())
86   Вызывает f.close()
87   Обработчик исключения — except
88     Если f is not None
89       Вызывает f.close()
90     Выбрасывает исключение — raise UnresponsiveTargetError
92 Возвращает result
```

<a id="sym-2113337"></a>

## getRawParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 94 · function

```
getRawParameter(self, param_id)
```

AST · строки 94–109

```
95 Операция — """ Returns (http error code, a json string containing all the information about the param including its current value) """
96 Записывает в result значение (None, "")
97 Записывает в f значение None
98 Защищённый блок — try
99   Записывает в f значение urllib.request.urlopen(self.url + '/options?action=get&paramid=' + param_id + '&configid=0', timeout=5)
100   Записывает в result значение (f.getcode(), f.read())
101   Вызывает f.close()
103   Обработчик исключения — except
104     Если f is not None
105       Вызывает f.close()
106     Вызывает print(('getRawParameter failed;  http code = ' + str(result)))
107     Выбрасывает исключение — raise
109 Возвращает result
```

<a id="sym-2113338"></a>

## getParameter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 111 · function

```
getParameter(self, param_id)
```

AST · строки 111–128

```
112 Операция — """ Returns (the http error code, the value of the param_id or an empty string if none or not found). """
113 Защищённый блок — try
114   Записывает в (code, response) значение self.getRawParameter(param_id)
115   Записывает в result значение (code, "")
116   Если code == self.__success
117     Записывает в response_value значение self.getValue(response)
119     Записывает в result значение (code, response_value)
120   Иначе
121     Вызывает print(('getParameter(' + param_id + ') failed;  http code = ' + str(code)))
123   Обработчик исключения — except UnresponsiveTargetError
124     Выбрасывает исключение — raise UnresponsiveTargetError
125   Обработчик исключения — except
126     Выбрасывает исключение — raise
128 Возвращает result
```

<a id="sym-2113339"></a>

## usage

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 131 · function

```
usage()
```

AST · строки 131–132

```
132 Вызывает print(__doc__)
```

<a id="sym-2113340"></a>

## demo

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 134 · function

```
demo(url)
```

AST · строки 134–169

```
135 Операция — """ Demonstrates how to use the client and grabs some useful information. """
136 Записывает в client значение Client(url)
138 Вызывает print("Beginning demo. Pausing between actions for readability.")
140 Операция — from time import sleep
141 Вызывает sleep (2)
143 Вызывает print("Current firmware version is: ", client.getFirmwareVersion())
145 Вызывает sleep(2)
147 Вызывает print()
148 Вызывает print("These are all the parameters which are visible to the API")
149 Вызывает print()
151 Вызывает sleep(2)
153 Записывает в readableParameters значение client.getReadableParameters()
154 Цикл — for param in readableParameters
155   Цикл — for param_id, description in list(param.items())
156     Вызывает print("%s: %s" % (param_id, description))
158 Вызывает sleep(2)
160 Вызывает print()
161 Вызывает print("These are all of the parameters which can possibly be set.")
162 Вызывает print()
164 Вызывает sleep(2)
166 Записывает в writeableParams значение client.getWriteableParameters()
167 Цикл — for param in writeableParams
168   Цикл — for param_id, description in list(param.items())
169     Вызывает print("%s: %s" % (param_id, description))
```

<a id="sym-2113341"></a>

## main

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 172 · function

```
main(argv)
```

AST · строки 172–211

```
173 Защищённый блок — try
174   Записывает в opts, args значение getopt.getopt(argv, "u:h", ["url=", "help"])
175   Обработчик исключения — except getopt.GetoptError
176     Вызывает usage()
177     Вызывает sys.exit(2)
179 Записывает в url значение None
181 Цикл — for opt, arg in opts
182   Если opt in ("-h", "--help")
183     Вызывает usage()
184     Вызывает sys.exit()
185   Иначе, если opt in ("-u", "--url")
186     Записывает в url значение arg
188   Если url is None
189     Вызывает usage()
190     Вызывает sys.exit()
191   Иначе
192     Вызывает demo(url)
195 Вложенное определение — def run(self):
209 Вложенное определение — def stop(self):
```

<a id="sym-2113342"></a>

## main::run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 195 · function

```
main::run(self)
```

AST · строки 195–207

```
196 Записывает в c значение Client(self.url)
197 Записывает в connection значение c.connect()
198 Если connection
199   Цикл с условием — while not self.__stop
200     Записывает в events значение c.waitForConfigEvents(connection)
201     Цикл — for event in events
202       Если (event["param_id"] == "eParamID_DisplayTimecode")
203         Вызывает self.__setTimecode(event["str_value"])
204         Выходит из ближайшего цикла или switch — break
205   Вызывает print("Listener stopping.")
206 Иначе
207   Вызывает print("Failed to connect to", self.url)
```

<a id="sym-2113343"></a>

## main::stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/kipro/thirdparty/aja/embedded/rest/kumo.py, строка 209 · function

```
main::stop(self)
```

AST · строки 209–211

```
210 Операция — """ Tell the listener to stop listening and the thread to exit. """
211 Записывает в self.__stop значение True
```

<a id="sym-2113344"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 26 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 26–44

```
27 Вызывает super().__init__(name, address, **kwargs)
29 Записывает в self.auto_connect значение False
30 Записывает в self._battery значение 1.0
31 Записывает в self.look_for_device значение True
33 Записывает в self.query_timer значение QtCore.QTimer(self)
34 Вызывает self.query_timer.timeout.connect(self.query_mobile)
35 Записывает в sleep_time_in_ms значение 1000 * 5
36 Вызывает self.query_timer.start(sleep_time_in_ms)
37 Записывает в self._query_time значение datetime.datetime.now()
39 Записывает в self.display_on значение True
40 Записывает в osc_port_setting значение DeviceLiveLinkFace.csettings['osc_port']
41 Вызывает osc_port_setting.signal_setting_changed.connect( lambda: self._check_recreate_osc_client())
43 Вызывает osc_port_setting.signal_setting_overridden.connect( lambda: self._check_recreate_osc_client())
```

<a id="sym-2113345"></a>

## setting_overrides

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 46 · function

```
setting_overrides(self)
```

AST · строки 46–49

```
47 Возвращает super().setting_overrides() + [ DeviceLiveLinkFace.csettings['osc_port'], ]
```

<a id="sym-2113346"></a>

## device_osc_port

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 52 · function

```
int device_osc_port(self)
```

AST · строки 52–53

```
53 Возвращает DeviceLiveLinkFace.csettings['osc_port'].get_value(self.name)
```

<a id="sym-2113347"></a>

## battery

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 56 · function

```
battery(self)
```

AST · строки 56–57

```
57 Возвращает self._battery
```

<a id="sym-2113348"></a>

## battery

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 60 · function

```
battery(self, value)
```

AST · строки 60–64

```
61 Записывает в self._battery значение value
64 Записывает в self._query_time значение datetime.datetime.now()
```

<a id="sym-2113349"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 66 · function

```
set_take(self, value)
```

AST · строки 66–67

```
67 Вызывает self.send_osc_message(osc.TAKE, value)
```

<a id="sym-2113350"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 69 · function

```
set_slate(self, value)
```

AST · строки 69–70

```
70 Вызывает self.send_osc_message(osc.SLATE, value)
```

<a id="sym-2113351"></a>

## connect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 72 · function

```
connect_listener(self)
```

AST · строки 72–77

```
74 Если self.is_disconnected
75   Записывает в self.status значение DeviceStatus.CLOSED
77 Записывает в self.status значение DeviceStatus.READY
```

<a id="sym-2113352"></a>

## disconnect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 79 · function

```
disconnect_listener(self)
```

AST · строки 79–80

```
80 Вызывает super().disconnect_listener()
```

<a id="sym-2113353"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 82 · function

```
launch(self)
```

AST · строки 82–100

```
83 Записывает в unreal_devices значение CONFIG.unreal_device_addresses()
85 Если not unreal_devices
86   Вызывает LOGGER.warning(f'{self.name}: does not have an Unreal device to stream to. Please add one')
87   Записывает в self.status значение DeviceStatus.DISCONNECTED
88   Завершает вызов без значения
91 Вызывает self.send_osc_message(osc.LIVE_LINK_SUBJECT, self.name)
92 Вызывает self.send_osc_message(osc.ARSESSION_START, 1)
94 Вызывает self.send_osc_message(osc.CLEAR_LIVE_LINK_ADDRESSES, 1)
96 Цикл — for unreal_address in unreal_devices
97   Вызывает self.send_osc_message(osc.ADD_LIVE_LINK_ADDRESS, [unreal_address, 11111])
100 Вызывает self.send_osc_message(osc.LIVE_LINK_STREAM_START, 1)
```

<a id="sym-2113354"></a>

## close

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 102 · function

```
close(self)
```

AST · строки 102–104

```
104 Вызывает self.send_osc_message(osc.ARSESSION_STOP, 1)
```

<a id="sym-2113355"></a>

## query_mobile

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 106 · function

```
query_mobile(self)
```

AST · строки 106–127

```
107 Операция — """
    Poll the mobile every 5 seconds by sending it two OSC commands osc.OSC_ADD_SEND_TARGET and osc.BATTERY_QUERY
    osc.OSC_ADD_SEND_TARGET gives the mobile an address to send OSC commands back to
    osc.BATTERY_QUERY send the battery % but also is used to make sure the app is still alive by resetting a timer
    The mobile will not be connected until it recieves a osc.BATTERY command
    """
113 Если self.status > DeviceStatus.DISCONNECTED and (datetime.datetime.now() - self._query_time) > datetime.timedelta(seconds=11)
114   Вызывает self.disconnect_listener()
116 Если self.look_for_device
117   Если len(CONFIG.unreal_device_addresses()) > 0
118     Если self.status > DeviceStatus.DISCONNECTED
119       Вызывает self.battery_query()
120     Иначе
121       Вызывает self.osc_add_send_target()
122       Вызывает self.battery_query()
123   Иначе
124     Вызывает LOGGER.warning(f'{self.name}: is trying to connect but the "Take Recorder" machine is not set in the Settings')
126 Если self.status == DeviceStatus.DELETE
127   Вызывает self.query_timer.stop()
```

<a id="sym-2113356"></a>

## battery_query

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 130 · function

```
battery_query(self)
```

AST · строки 130–131

```
131 Вызывает self.send_osc_message(osc.BATTERY_QUERY, 1, log=False)
```

<a id="sym-2113357"></a>

## osc_add_send_target

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 134 · function

```
osc_add_send_target(self)
```

AST · строки 134–135

```
135 Вызывает self.send_osc_message(osc.OSC_ADD_SEND_TARGET, [SETTINGS.ADDRESS.get_value(), CONFIG.OSC_SERVER_PORT.get_value()], log=True)
```

<a id="sym-2113358"></a>

## osc_add_send_target_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 137 · function

```
osc_add_send_target_confirm(self)
```

AST · строки 137–142

```
139 Если self.is_disconnected
141   Записывает в self.status значение DeviceStatus.OPEN
142   Вызывает self.launch()
```

<a id="sym-2113359"></a>

## record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 144 · function

```
record_start(self, slate, take, description)
```

AST · строки 144–148

```
145 Если self.is_disconnected or not self.is_recording_device
146   Завершает вызов без значения
148 Вызывает self.send_osc_message(osc.RECORD_START, [slate, take])
```

<a id="sym-2113360"></a>

## toggle_display

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 151 · function

```
toggle_display(self)
```

AST · строки 151–157

```
152 Если self.display_on
153   Вызывает self.send_osc_message(osc.DISPLAY_OFF, 1)
154   Записывает в self.display_on значение False
155 Иначе
156   Вызывает self.send_osc_message(osc.DISPLAY_ON, 1)
157   Записывает в self.display_on значение True
```

<a id="sym-2113361"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 163 · function

```
__init__(self, name, device_hash, address, icons, parent=None)
```

AST · строки 163–164

```
164 Вызывает super().__init__(name, device_hash, address, icons, parent=parent)
```

<a id="sym-2113362"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 166 · function

```
_add_control_buttons(self)
```

AST · строки 166–188

```
167 Вызывает super()._add_control_buttons()
168 Записывает в self.look_for_button значение self.add_control_button(':/icons/images/icon_radar_disabled.png', icon_hover=':/icons/images/icon_radar_hover.png', icon_disabled=':/icons/images/icon_radar_disabled.png', icon_on=':/icons/images/icon_radar.png', icon_hover_on=':/icons/images/icon_radar_hover.png', icon_disabled_on=':/icons/images/icon_radar_disabled.png', tool_tip='Look for mobile', checkable=True, checked=True)
177 Записывает в self.disp_button значение self.add_control_button(':/icons/images/icon_record_disabled.png', icon_hover=':/icons/images/icon_record_hover.png', icon_disabled=':/icons/images/icon_record_disabled.png', icon_on=':/icons/images/icon_record.png', icon_hover_on=':/icons/images/icon_record_hover.png', icon_disabled_on=':/icons/images/icon_record_disabled.png', tool_tip='Toggle Device Display', checkable=True, checked=True)
187 Вызывает self.look_for_button.clicked.connect(self.look_for_button_clicked)
188 Вызывает self.disp_button.clicked.connect(self.toggle_display)
```

<a id="sym-2113363"></a>

## set_battery

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 190 · function

```
set_battery(self, value)
```

AST · строки 190–199

```
191 Записывает в rounded_value значение int(round(value * 100 / 10.0)) * 10
193 Записывает в qrc_path значение f":/icons/images/icon_livelinkface_{rounded_value}.png"
194 Записывает в pixmap значение QtGui.QPixmap(qrc_path)
196 Если pixmap.isNull()
197   Записывает в pixmap значение self.icon_for_state("enabled").pixmap(QtCore.QSize(30, 30))
199 Вызывает self.device_icon.setPixmap(pixmap)
```

<a id="sym-2113364"></a>

## toggle_display

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 201 · function

```
toggle_display(self, value)
```

AST · строки 201–202

```
202 Вызывает self.signal_device_widget_toggle_display.emit(self)
```

<a id="sym-2113365"></a>

## look_for_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkface/plugin_livelinkface.py, строка 205 · function

```
look_for_button_clicked(self)
```

AST · строки 205–209

```
206 Если self.look_for_button.isChecked()
207   Вызывает self.signal_device_widget_connect.emit(self)
208 Иначе
209   Вызывает self.signal_device_widget_disconnect.emit(self)
```

<a id="sym-2113366"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 90 · function

```
__init__(self, name, address, *args, **kwargs)
```

AST · строки 90–99

```
91 Вызывает super().__init__(name, address, *args, **kwargs)
93 Присваивание — self.widget: DeviceWidgetLiveLinkHub
94 Записывает в self.setting_spoke_mode значение BoolSetting( attr_name='spoke_mode', nice_name='Spoke Mode', value=kwargs.pop('spoke_mode', False), tool_tip='Whether to start this instance of Live Link Hub in "spoke" topology mode', )
```

<a id="sym-2113367"></a>

## llh_proj_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 102 · function

```
pathlib.Path llh_proj_dir(self)
```

AST · строки 102–105

```
103 Операция — ''' Returns the directory containing LiveLinkHub.uproject (and logs, etc). '''
104 Записывает в engine_dir значение pathlib.Path(CONFIG.ENGINE_DIR.get_value(self.name))
105 Возвращает engine_dir / 'Source' / 'Programs' / 'LiveLinkHub'
```

<a id="sym-2113368"></a>

## _resolved_vendor_plugin_paths

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 107 · function

```
list[str] _resolved_vendor_plugin_paths(self)
```

AST · строки 107–125

```
108 Операция — '''
    Returns the configured vendor plugin paths with empty entries removed.
    Relative paths are resolved against the workspace root (parent of ENGINE_DIR),
    matching the convention used by InstalledLiveLinkHubBuild.xml.
    '''
113 Записывает в raw_paths значение DeviceLiveLinkHub.csettings['vendor_plugin_paths'].get_value(self.name) or []
114 Записывает в workspace_root значение pathlib.Path(CONFIG.ENGINE_DIR.get_value(self.name)).parent
116 Обновляет resolved операцией : list[str] = с []
117 Цикл — for entry in raw_paths
118   Записывает в entry значение (entry or '').strip()
119   Если not entry
120     Переходит к следующей итерации — continue
121   Записывает в path значение pathlib.Path(entry)
122   Если not path.is_absolute()
123     Записывает в path значение workspace_root / path
124   Вызывает resolved.append(str(path))
125 Возвращает resolved
```

<a id="sym-2113369"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 129 · function

```
plugin_settings(cls)
```

AST · строки 129–130

```
130 Возвращает list(cls.csettings.values())
```

<a id="sym-2113370"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 133 · function

```
device_settings(self)
```

AST · строки 133–136

```
134 Возвращает Device.device_settings(self) + [ self.setting_spoke_mode ]
```

<a id="sym-2113371"></a>

## setting_overrides

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 139 · function

```
setting_overrides(self)
```

AST · строки 139–148

```
140 Возвращает [ DeviceUnreal.csettings['udpmessaging_unicast_endpoint'], DeviceUnreal.csettings['udpmessaging_extra_static_endpoints'], DeviceLiveLinkHub.csettings['command_line_arguments'], DeviceLiveLinkHub.csettings['session_path'], DeviceLiveLinkHub.csettings['vendor_plugin_paths'], CONFIG.ENGINE_DIR, CONFIG.SOURCE_CONTROL_WORKSPACE, ]
```

<a id="sym-2113372"></a>

## plugin_header_widget_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 152 · function

```
plugin_header_widget_config(cls)
```

AST · строки 152–153

```
153 Возвращает super().plugin_header_widget_config() & ~PluginHeaderWidgets.AUTOJOIN_MU
```

<a id="sym-2113373"></a>

## device_widget_registered

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 156 · function

```
device_widget_registered(self, device_widget: DeviceWidgetLiveLinkHub)
```

AST · строки 156–170

```
157 Вызывает super().device_widget_registered(device_widget)
160 Если self.setting_spoke_mode.get_value()
161   Записывает в current_mode значение LiveLinkHubTopologyMode.Spoke
162 Иначе
163   Записывает в current_mode значение LiveLinkHubTopologyMode.Hub
165 Вызывает device_widget.mode_dropdown.setCurrentIndex(current_mode)
168 Вызывает device_widget.signal_device_widget_spoke_mode.connect( lambda new_is_spoke: self.setting_spoke_mode.update_value(new_is_spoke) )
```

<a id="sym-2113374"></a>

## executable_filename

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 174 · function

```
executable_filename(self)
```

AST · строки 174–175

```
175 Возвращает DeviceLiveLinkHub.csettings['executable_name'].get_value()
```

<a id="sym-2113375"></a>

## extra_cmdline_args_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 179 · function

```
extra_cmdline_args_setting(self)
```

AST · строки 179–180

```
180 Возвращает DeviceLiveLinkHub.csettings['command_line_arguments'].get_value(self.name)
```

<a id="sym-2113376"></a>

## session_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 183 · function

```
session_path(self)
```

AST · строки 183–184

```
184 Возвращает DeviceLiveLinkHub.csettings['session_path'].get_value(self.name)
```

<a id="sym-2113377"></a>

## setup_osc_client

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 187 · function

```
setup_osc_client(self, osc_port)
```

AST · строки 187–189

```
188 Операция — ''' Live Link Hub devices should not send or receive OSC '''
189 Завершает вызов без значения
```

<a id="sym-2113378"></a>

## send_osc_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 192 · function

```
send_osc_message(self, command, value, log=True)
```

AST · строки 192–194

```
193 Операция — ''' Live Link Hub devices should not send or receive OSC '''
194 Завершает вызов без значения
```

<a id="sym-2113379"></a>

## get_remote_log_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 197 · function

```
get_remote_log_path(self)
```

AST · строки 197–198

```
198 Возвращает self.llh_proj_dir / 'Saved' / 'Logs'
```

<a id="sym-2113380"></a>

## generate_unreal_command_line_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 201 · function

```
generate_unreal_command_line_args(self, map_name: str)
```

AST · строки 201–234

```
202 Обновляет command_line_args операцией : list[str] = с []
203 Вызывает command_line_args.append(f'{self.extra_cmdline_args_setting}')
205 Вызывает command_line_args.append(f'Log={self.log_filename}')
207 Если self.setting_spoke_mode.get_value() == False
208   Вызывает command_line_args.extend(['-hub', '-UDPMESSAGING_SHARE_KNOWN_NODES=1'])
210 Иначе
211   Вызывает command_line_args.append('-spoke')
214 Вызывает command_line_args.extend(self.build_udpmessaging_args())
216 Если self.session_path
217   Вызывает command_line_args.append(f' -SessionPath="{self.session_path}"')
222 Записывает в vendor_plugin_paths значение self._resolved_vendor_plugin_paths()
223 Если vendor_plugin_paths
224   Записывает в plugin_names значение ','.join(pathlib.Path(p).stem for p in vendor_plugin_paths)
225   Вызывает command_line_args.append(f'-EnablePlugins={plugin_names}')
227 Если DeviceLiveLinkHub.csettings['disable_crash_recovery'].get_value()
228   Вызывает command_line_args.append( ' -ini:Engine:' '[/Script/LiveLinkHub.LiveLinkHubSettings]:' 'bEnableCrashRecovery=false' )
234 Возвращает ' '.join(command_line_args)
```

<a id="sym-2113381"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 237 · function

```
launch(self, map_name: str)
```

AST · строки 237–260

```
238 Записывает в map_name значение ''
240 Записывает в exe_path, args значение self.generate_unreal_command_line(map_name)
241 Вызывает LOGGER.info(f"Launching Live Link Hub: {exe_path} {args}")
242 Вызывает self.last_launch_command.update_value(f'{exe_path} {args}')
244 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=exe_path, prog_args=args, prog_name=self.LLH_PROG_NAME, caller=self.name, update_clients_with_stdout=False, )
252 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=self.LLH_PROG_NAME, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
```

<a id="sym-2113382"></a>

## close

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 263 · function

```
close(self, force=False, soft_kill_timeout=None)
```

AST · строки 263–276

```
264 Записывает в llh_puuids значение self.program_start_queue.running_puuids_named(self.LLH_PROG_NAME)
267 Если soft_kill_timeout is None
268   Записывает в soft_kill_timeout значение DeviceLiveLinkHub.csettings['soft_kill_timeout'].get_value(self.name)
270 Если not llh_puuids
271   Записывает в self.status значение DeviceStatus.CLOSED
272 Иначе
273   Записывает в self.status значение DeviceStatus.CLOSING
274   Цикл — for llh_puuid in llh_puuids
275     Записывает в _, msg значение message_protocol.create_kill_process_message(llh_puuid, soft_kill_timeout)
276     Вызывает self.unreal_client.send_message(msg)
```

<a id="sym-2113383"></a>

## do_program_running_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 279 · function

```
do_program_running_update(self, prog: ProgramStartQueueItem)
```

AST · строки 279–283

```
280 Вызывает super().do_program_running_update(prog)
282 Если prog.name == self.LLH_PROG_NAME
283   Записывает в self.status значение DeviceStatus.OPEN
```

<a id="sym-2113384"></a>

## do_program_ended_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 286 · function

```
do_program_ended_update( self, *, program_name: str, returncode: int, get_stdout_str: Callable[[], str], get_stderr_str: Callable[[], str], )
```

AST · строки 286–304

```
294 Вызывает super().do_program_ended_update( program_name=program_name, returncode=returncode, get_stdout_str=get_stdout_str, get_stderr_str=get_stderr_str )
301 Если program_name == self.LLH_PROG_NAME
302   Записывает в self.status значение DeviceStatus.CLOSED
303   Если DeviceLiveLinkHub.csettings['retrieve_logs'].get_value()
304     Вызывает self.start_retrieve_log(returncode)
```

<a id="sym-2113385"></a>

## _request_roles_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 307 · function

```
_request_roles_file(self)
```

AST · строки 307–309

```
309 Завершает вызов без значения
```

<a id="sym-2113386"></a>

## _queue_all_builds

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 312 · function

```
UUID|None _queue_all_builds( self, requesting_device: DeviceUnreal, puuid_dependency: UUID | None = None, )
```

AST · строки 312–326

```
317 Записывает в ubt_args значение f'LiveLinkHub {requesting_device.target_platform} Development -Progress'
323 Цикл — for plugin_path in self._resolved_vendor_plugin_paths()
324   Записывает в plugin_name значение pathlib.Path(plugin_path).stem
325   Обновляет ubt_args операцией += с f' -EnablePlugin={plugin_name}'
326 Возвращает requesting_device._queue_build('livelinkhub', ubt_args, puuid_dependency)
```

<a id="sym-2113387"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 332 · function

```
__init__(self, *args, **kwargs)
```

AST · строки 332–335

```
333 Вызывает super().__init__(*args, **kwargs)
335 Присваивание — self.mode_dropdown: QtWidgets.QComboBox
```

<a id="sym-2113388"></a>

## app_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 339 · function

```
app_name(self)
```

AST · строки 339–340

```
340 Возвращает 'Live Link Hub'
```

<a id="sym-2113389"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 343 · function

```
_add_control_buttons(self)
```

AST · строки 343–345

```
344 Записывает в self._autojoin_visible значение False
345 Вызывает super()._add_control_buttons()
```

<a id="sym-2113390"></a>

## add_widget_to_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 348 · function

```
add_widget_to_layout(self, widget)
```

AST · строки 348–362

```
349 Если widget == self.name_line_edit
350   Вызывает self._add_mode_dropdown()
353   Записывает в added_width значение ( self.mode_dropdown.minimumSize().width() + 2 * self.layout.spacing() + self.mode_dropdown.contentsMargins().left() + self.mode_dropdown.contentsMargins().right())
359   Записывает в le_maxwidth значение self.name_line_edit.maximumWidth() - added_width
360   Вызывает self.name_line_edit.setMaximumWidth(le_maxwidth)
362 Вызывает super().add_widget_to_layout(widget)
```

<a id="sym-2113391"></a>

## populate_context_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 365 · function

```
populate_context_menu(self, cmenu: QtWidgets.QMenu)
```

AST · строки 365–369

```
366 Вызывает cmenu.addAction('Include in build' if self.exclude_from_build else 'Exclude from build', lambda: self.signal_exclude_from_build_toggled.emit())
368 Вызывает cmenu.addAction('Open fetched log', lambda: self.signal_open_last_log.emit(self))
369 Вызывает cmenu.addAction('Copy last launch command', lambda: self.signal_copy_last_launch_command.emit(self))
```

<a id="sym-2113392"></a>

## _update_connected_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 372 · function

```
_update_connected_ui(self)
```

AST · строки 372–374

```
373 Вызывает super()._update_connected_ui()
374 Вызывает self.mode_dropdown.setDisabled(False)
```

<a id="sym-2113393"></a>

## _update_disconnected_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 377 · function

```
_update_disconnected_ui(self)
```

AST · строки 377–379

```
378 Вызывает super()._update_disconnected_ui()
379 Вызывает self.mode_dropdown.setDisabled(True)
```

<a id="sym-2113394"></a>

## _add_mode_dropdown

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 381 · function

```
_add_mode_dropdown(self)
```

AST · строки 381–396

```
382 Операция — '''
    Adds to the layout a dropdown to select which topology mode the device should be in.
    '''
386 Записывает в self.mode_dropdown значение QtWidgets.QComboBox(self)
387 Вызывает self.mode_dropdown.setFixedSize(40, 32)
388 Вызывает self.mode_dropdown.view().setFixedWidth(100)
389 Цикл — for mode in LiveLinkHubTopologyMode
390   Вызывает self.mode_dropdown.addItem(mode.name)
391   Вызывает self.mode_dropdown.setItemData(mode.value, self.icons[f'{mode.name}Mode'], QtCore.Qt.ItemDataRole.DecorationRole)
394 Вызывает self.add_widget_to_layout(self.mode_dropdown)
396 Вызывает self.mode_dropdown.currentIndexChanged.connect(self._on_mode_dropdown_current_index_changed)
```

<a id="sym-2113395"></a>

## _on_mode_dropdown_current_index_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/livelinkhub/plugin_livelinkhub.py, строка 398 · function

```
_on_mode_dropdown_current_index_changed(self, idx: int)
```

AST · строки 398–399

```
399 Вызывает self.signal_device_widget_spoke_mode.emit(idx == LiveLinkHubTopologyMode.Spoke)
```

<a id="sym-2113396"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 39 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 39–64

```
40 Вызывает super().__init__(name, address, **kwargs)
42 Записывает в self.trigger_start значение True
43 Записывает в self.trigger_stop значение True
45 Записывает в self.client значение None
47 Записывает в self._slate значение 'slate'
48 Записывает в self._take значение 1
51 Записывает в self.message_queue значение deque()
53 Записывает в self.socket значение None
54 Записывает в self.close_socket значение False
55 Записывает в self.last_activity значение datetime.datetime.now()
56 Записывает в self.awaiting_echo_response значение False
57 Записывает в self.command_response_callbacks значение { "Connect": self.on_motive_connect_response, "Disconnect": lambda _: None, "Echo": self.on_motive_echo_response, "SetRecordTakeName": self.on_motive_record_take_name_set, "StartRecording": self.on_motive_recording_started, "StopRecording": self.on_motive_recording_stopped}
64 Записывает в self.motive_connection_thread значение None
```

<a id="sym-2113397"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 67 · function

```
plugin_settings()
```

AST · строки 67–68

```
68 Возвращает Device.plugin_settings() + [DeviceMotive.setting_motive_port]
```

<a id="sym-2113398"></a>

## send_request_to_motive

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 70 · function

```
send_request_to_motive(self, request, *args)
```

AST · строки 70–80

```
71 Операция — """ Sends a request message to Motive's command port. """
72 Записывает в message_str значение request
73 Если args
74   Обновляет message_str операцией += с ',' + ','.join(args)
76 Записывает в message_str_len значение len(message_str) + 1
77 Записывает в data значение struct.pack( f"HH{message_str_len}s", self.NAT_REQUEST, 4 + message_str_len, message_str.encode('utf-8'))
80 Вызывает self.message_queue.appendleft((data, request))
```

<a id="sym-2113399"></a>

## send_echo_request

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 82 · function

```
send_echo_request(self)
```

AST · строки 82–101

```
83 Операция — """
    Sends an echo request to Motive if not already waiting for an echo
    response.
    """
87 Если self.awaiting_echo_response
88   Завершает вызов без значения
90 Записывает в self.awaiting_echo_response значение True
92 Записывает в message значение self.NAT_ECHOREQUEST
93 Записывает в message_str значение "Ping"
94 Записывает в packet_size значение len(message_str) + 1
96 Записывает в data значение message.to_bytes(2, byteorder='little')
97 Обновляет data операцией += с packet_size.to_bytes(2, byteorder='little')
99 Обновляет data операцией += с message_str.encode('utf-8')
100 Обновляет data операцией += с b'\0'
101 Вызывает self.message_queue.appendleft((data, "Echo"))
```

<a id="sym-2113400"></a>

## on_motive_echo_response

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 103 · function

```
on_motive_echo_response(self, response)
```

AST · строки 103–107

```
104 Операция — """
    Callback that is exectued when Motive has responded to an echo request.
    """
107 Записывает в self.awaiting_echo_response значение False
```

<a id="sym-2113401"></a>

## is_connected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 110 · function

```
is_connected(self)
```

AST · строки 110–111

```
111 Возвращает self.socket is not None
```

<a id="sym-2113402"></a>

## connect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 113 · function

```
connect_listener(self)
```

AST · строки 113–128

```
114 Операция — """ Connect to Motive's socket """
115 Записывает в self.close_socket значение False
117 Записывает в self.socket значение socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
118 Вызывает self.socket.bind(('', 0))
120 Записывает в self.last_activity значение datetime.datetime.now()
122 Записывает в self.motive_connection_thread значение Thread(target=self.motive_connection)
123 Вызывает self.motive_connection_thread.start()
125 Записывает в self.awaiting_echo_response значение False
127 Записывает в connect_message значение struct.pack("HH", self.NAT_CONNECT, 0)
128 Вызывает self.message_queue.appendleft((connect_message, "Connect"))
```

<a id="sym-2113403"></a>

## on_motive_connect_response

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 130 · function

```
on_motive_connect_response(self, response)
```

AST · строки 130–144

```
131 Операция — """
    Callback executed when a response to a connect message is received.
    """
134 Записывает в message_id значение int.from_bytes(response[0:2], byteorder='little')
135 Если message_id != self.NAT_SERVERINFO
136   Вызывает LOGGER.error(f"Unexpected connect response {message_id}")
137   Завершает вызов без значения
143 Если self.is_disconnected
144   Записывает в self.status значение DeviceStatus.CLOSED
```

<a id="sym-2113404"></a>

## disconnect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 146 · function

```
disconnect_listener(self)
```

AST · строки 146–156

```
147 Операция — """ Disconnect from Motive """
148 Если self.is_connected
149   Записывает в disconnect_message значение struct.pack("HH", self.NAT_DISCONNECT, 0)
150   Вызывает self.message_queue.appendleft((disconnect_message, "Disconnect"))
152   Записывает в self.close_socket значение True
153   Вызывает self.motive_connection_thread.join()
156   Вызывает super().disconnect_listener()
```

<a id="sym-2113405"></a>

## motive_connection

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 158 · function

```
motive_connection(self)
```

AST · строки 158–206

```
159 Операция — """
    Thread procedure for socket connection between Switchboard and Motive.
    """
162 Записывает в ping_interval значение 1.0
163 Записывает в disconnect_timeout значение 3.0
165 Цикл с условием — while self.is_connected
166   Защищённый блок — try
167     Записывает в rlist значение [self.socket]
168     Записывает в wlist значение []
169     Записывает в xlist значение []
170     Записывает в read_timeout значение 0.2
172     Если len(self.message_queue)
173       Записывает в message_bytes, cmd_name значение self.message_queue.pop()
175       Вызывает self._flush_read_sockets()
176       Вызывает self.socket.sendto( message_bytes, (self.address, self.setting_motive_port.get_value()))
181       Записывает в read_sockets, _, _ значение select.select( rlist, wlist, xlist, read_timeout)
183       Цикл — for rs in read_sockets
184         Записывает в received_data значение rs.recv(4096)
185         Вызывает self.process_message(received_data, cmd_name)
186     Иначе
187       Вызывает time.sleep(0.01)
189     Записывает в activity_delta значение datetime.datetime.now() - self.last_activity
191     Если activity_delta.total_seconds() > disconnect_timeout
192       Выбрасывает исключение — raise Exception("Connection timeout")
193     Иначе, если activity_delta.total_seconds() > ping_interval
194       Вызывает self.send_echo_request()
196     Если self.close_socket and len(self.message_queue) == 0
197       Вызывает self.socket.shutdown(socket.SHUT_RDWR)
198       Вызывает self.socket.close()
199       Записывает в self.socket значение None
200       Выходит из ближайшего цикла или switch — break
202     Обработчик исключения — except Exception as e
203       Вызывает LOGGER.warning(f"{self.name}: Disconnecting due to: {e}")
204       Вызывает self.device_qt_handler.signal_device_client_disconnected.emit( self)
206       Выходит из ближайшего цикла или switch — break
```

<a id="sym-2113406"></a>

## _flush_read_sockets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 208 · function

```
_flush_read_sockets(self)
```

AST · строки 208–225

```
209 Операция — """ Flushes all sockets used for receiving data. """
210 Записывает в rlist значение [self.socket]
211 Записывает в wlist значение []
212 Записывает в xlist значение []
213 Записывает в read_timeout значение 0
214 Записывает в read_sockets, _, _ значение select.select(rlist, wlist, xlist, read_timeout)
215 Цикл — for rs in read_sockets
216   Записывает в orig_timeout значение rs.gettimeout()
217   Вызывает rs.settimeout(0)
218   Записывает в data значение b'foo'
219   Защищённый блок — try
220     Цикл с условием — while len(data) > 0
221       Записывает в data значение rs.recv(32768)
222     Обработчик исключения — except socket.error
223       Операция — pass
224   finally
225     Вызывает rs.settimeout(orig_timeout)
```

<a id="sym-2113407"></a>

## process_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 227 · function

```
process_message(self, data, cmd_name)
```

AST · строки 227–245

```
228 Операция — """ Processes incoming messages sent by Motive. """
230 Записывает в self.last_activity значение datetime.datetime.now()
231 Записывает в message_id значение int.from_bytes(data[0:2], byteorder='little')
233 Если message_id in ( self.NAT_SERVERINFO, self.NAT_RESPONSE, self.NAT_ECHORESPONSE)
235   Если cmd_name in self.command_response_callbacks
236     Вызывает self.command_response_callbacks[cmd_name](data)
237   Иначе
238     Вызывает LOGGER.error( f"{self.name}: Could not find callback for " f"{cmd_name} request")
241     Операция — assert(False)
242 Иначе, если message_id == self.NAT_UNRECOGNIZED_REQUEST
243   Вызывает LOGGER.error( f"{self.name}: Server did not recognize {cmd_name} request")
245   Операция — assert(False)
```

<a id="sym-2113408"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 247 · function

```
set_slate(self, value)
```

AST · строки 247–251

```
248 Операция — """ Notify Motive when slate name was changed. """
249 Записывает в self._slate значение value
250 Вызывает self.send_request_to_motive( "SetRecordTakeName", utils.capture_name(self._slate, self._take))
```

<a id="sym-2113409"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 253 · function

```
set_take(self, value)
```

AST · строки 253–257

```
254 Операция — """ Notify Motive when Take number was changed. """
255 Записывает в self._take значение value
256 Вызывает self.send_request_to_motive( "SetRecordTakeName", utils.capture_name(self._slate, self._take))
```

<a id="sym-2113410"></a>

## on_motive_record_take_name_set

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 259 · function

```
on_motive_record_take_name_set(self, response)
```

AST · строки 259–261

```
260 Операция — """ Callback that is executed when the take name was set in Motive. """
261 Операция — pass
```

<a id="sym-2113411"></a>

## record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 263 · function

```
record_start(self, slate, take, description)
```

AST · строки 263–274

```
264 Операция — """
    Called by switchboard_dialog when recording was started, will start
    recording in Motive.
    """
268 Если self.is_disconnected or not self.trigger_start
269   Завершает вызов без значения
271 Вызывает self.set_slate(slate)
272 Вызывает self.set_take(take)
274 Вызывает self.send_request_to_motive('StartRecording')
```

<a id="sym-2113412"></a>

## on_motive_recording_started

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 276 · function

```
on_motive_recording_started(self, response)
```

AST · строки 276–278

```
277 Операция — """ Callback that is exectued when Motive has started recording. """
278 Вызывает self.record_start_confirm(self.timecode())
```

<a id="sym-2113413"></a>

## record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 280 · function

```
record_stop(self)
```

AST · строки 280–288

```
281 Операция — """
    Called by switchboard_dialog when recording was stopped, will stop
    recording in Motive.
    """
285 Если self.is_disconnected or not self.trigger_stop
286   Завершает вызов без значения
288 Вызывает self.send_request_to_motive('StopRecording')
```

<a id="sym-2113414"></a>

## on_motive_recording_stopped

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 290 · function

```
on_motive_recording_stopped(self, response)
```

AST · строки 290–292

```
291 Операция — """ Callback that is exectued when Motive has stopped recording. """
292 Вызывает self.record_stop_confirm(self.timecode(), paths=None)
```

<a id="sym-2113415"></a>

## timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 294 · function

```
timecode(self)
```

AST · строки 294–295

```
295 Возвращает '00:00:00:00'
```

<a id="sym-2113416"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 299 · function

```
__init__(self, name, device_hash, address, icons, parent=None)
```

AST · строки 299–300

```
300 Вызывает super().__init__(name, device_hash, address, icons, parent=parent)
```

<a id="sym-2113417"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 302 · function

```
_add_control_buttons(self)
```

AST · строки 302–339

```
303 Вызывает super()._add_control_buttons()
304 Записывает в self.trigger_start_button значение self.add_control_button( ':/icons/images/icon_trigger_start_disabled.png', icon_hover=':/icons/images/icon_trigger_start_hover.png', icon_disabled=':/icons/images/icon_trigger_start_disabled.png', icon_on=':/icons/images/icon_trigger_start.png', icon_hover_on=':/icons/images/icon_trigger_start_hover.png', icon_disabled_on=':/icons/images/icon_trigger_start_disabled.png', tool_tip='Trigger when recording starts', checkable=True, checked=True)
314 Записывает в self.trigger_stop_button значение self.add_control_button( ':/icons/images/icon_trigger_stop_disabled.png', icon_hover=':/icons/images/icon_trigger_stop_hover.png', icon_disabled=':/icons/images/icon_trigger_stop_disabled.png', icon_on=':/icons/images/icon_trigger_stop.png', icon_hover_on=':/icons/images/icon_trigger_stop_hover.png', icon_disabled_on=':/icons/images/icon_trigger_stop_disabled.png', tool_tip='Trigger when recording stops', checkable=True, checked=True)
324 Записывает в self.connect_button значение self.add_control_button( ':/icons/images/icon_connect.png', icon_hover=':/icons/images/icon_connect_hover.png', icon_disabled=':/icons/images/icon_connect_disabled.png', icon_on=':/icons/images/icon_connected.png', icon_hover_on=':/icons/images/icon_connected_hover.png', icon_disabled_on=':/icons/images/icon_connected_disabled.png', tool_tip='Connect/Disconnect from listener')
333 Вызывает self.trigger_start_button.clicked.connect(self.trigger_start_clicked)
334 Вызывает self.trigger_stop_button.clicked.connect(self.trigger_stop_clicked)
335 Вызывает self.connect_button.clicked.connect(self.connect_button_clicked)
338 Вызывает self.trigger_start_button.setDisabled(True)
339 Вызывает self.trigger_stop_button.setDisabled(True)
```

<a id="sym-2113418"></a>

## trigger_start_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 341 · function

```
trigger_start_clicked(self)
```

AST · строки 341–345

```
342 Если self.trigger_start_button.isChecked()
343   Вызывает self.signal_device_widget_trigger_start_toggled.emit(self, True)
344 Иначе
345   Вызывает self.signal_device_widget_trigger_start_toggled.emit(self, False)
```

<a id="sym-2113419"></a>

## trigger_stop_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 347 · function

```
trigger_stop_clicked(self)
```

AST · строки 347–351

```
348 Если self.trigger_stop_button.isChecked()
349   Вызывает self.signal_device_widget_trigger_stop_toggled.emit(self, True)
350 Иначе
351   Вызывает self.signal_device_widget_trigger_stop_toggled.emit(self, False)
```

<a id="sym-2113420"></a>

## connect_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 353 · function

```
connect_button_clicked(self)
```

AST · строки 353–357

```
354 Если self.connect_button.isChecked()
355   Вызывает self._connect()
356 Иначе
357   Вызывает self._disconnect()
```

<a id="sym-2113421"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 359 · function

```
_connect(self)
```

AST · строки 359–368

```
361 Вызывает self.connect_button.setChecked(True)
364 Вызывает self.trigger_start_button.setDisabled(False)
365 Вызывает self.trigger_stop_button.setDisabled(False)
368 Вызывает self.signal_device_widget_connect.emit(self)
```

<a id="sym-2113422"></a>

## _disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/motive/plugin_motive.py, строка 370 · function

```
_disconnect(self)
```

AST · строки 370–379

```
372 Вызывает self.connect_button.setChecked(False)
375 Вызывает self.trigger_start_button.setDisabled(True)
376 Вызывает self.trigger_stop_button.setDisabled(True)
379 Вызывает self.signal_device_widget_disconnect.emit(self)
```

<a id="sym-2113423"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 28 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 28–30

```
30 Вызывает super().__init__(name, address, **kwargs)
```

<a id="sym-2113424"></a>

## generate_unreal_exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 32 · function

```
generate_unreal_exe_path(self)
```

AST · строки 32–37

```
33 Записывает в exe_path значение self.settings['executable_path'].get_value()
34 Если exe_path == ''
35   Возвращает super().generate_unreal_exe_path()
37 Возвращает exe_path
```

<a id="sym-2113425"></a>

## generate_unreal_command_line_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 39 · function

```
generate_unreal_command_line_args(self, map_name)
```

AST · строки 39–53

```
40 Записывает в command_line_args значение ''
41 Записывает в uproject_path значение CONFIG.UPROJECT_PATH.get_value()
43 Записывает в custom_level_path значение self.settings['level_path'].get_value().strip()
44 Записывает в level_path значение custom_level_path if custom_level_path != '' else get_game_launch_level_path()
46 Если self.settings['executable_path'].get_value() == ''
47   Записывает в command_line_args значение f'{uproject_path} {level_path} -server'
48 Иначе
49   Записывает в command_line_args значение level_path
51 Обновляет command_line_args операцией += с f' -log -port={self.settings["multiplayer_port"].get_value()}'
53 Возвращает command_line_args
```

<a id="sym-2113426"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 56 · function

```
plugin_settings(cls)
```

AST · строки 56–57

```
57 Возвращает list(cls.settings.values()) + [DeviceUnreal.csettings['port']]
```

<a id="sym-2113427"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 59 · function

```
device_settings(self)
```

AST · строки 59–60

```
60 Возвращает [self.setting_address]
```

<a id="sym-2113428"></a>

## setting_overrides

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 62 · function

```
setting_overrides(self)
```

AST · строки 62–63

```
63 Возвращает []
```

<a id="sym-2113429"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/multiplayerserver/plugin_multiplayerserver.py, строка 67 · function

```
__init__(self, name, device_type, device_hash, address, parent=None)
```

AST · строки 67–73

```
69 Вызывает super().__init__(name, device_type, device_hash, address, parent=parent)
71 Вызывает self.autojoin_mu._button.setVisible(False)
72 Вызывает self.build_button.setDisabled(True)
73 Вызывает self.build_button.setVisible(False)
```

<a id="sym-2113430"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 37 · function

```
__init__(self, parent)
```

AST · строки 37–112

```
38 Вызывает QStandardItemModel.__init__(self, parent)
42 Записывает в self.show_disable_fso_btn значение False
45 Записывает в self.poll_gpu_stats значение False
49 Записывает в self.roundtrip_polling_period_ms значение 0
52 Записывает в self._next_roundrobin_poll_deviceIdx значение 0
55 Записывает в self.devicedatas значение OrderedDict()
57 Записывает в self.timer значение QTimer(self)
58 Вызывает self.timer.timeout.connect(self.poll_variable_sync_status)
60 Записывает в HEADER_DATA значение { 'Connected': 'If we are connected to the listener of this device', 'Node': 'The cluster name of this device', 'Host': 'The URL of the remote PC', 'Driver': 'GPU driver version', 'PresentMode': 'Current presentation mode. Only available once the render ' 'node process is running. Expects "Hardware Composed: ' 'Independent Flip"', 'Gpus': 'Informs if GPUs are synced.', 'Displays': 'Detected displays and whether they are in sync', 'SyncRate': 'Sync Frame Rate', 'HouseSync': 'Presence of an external sync signal connected to the remote ' 'Quadro Sync card', 'SyncSource': 'The source of the GPU sync signal', 'Mosaics': 'Display grids and their resolutions', 'Taskbar': 'Whether the taskbar is set to auto hide or always on top. It ' 'is recommended to be consistent across the cluster', 'InFocus': 'Whether nDisplay instance window is in focus. It is ' 'recommended to be in focus.', 'CpuUtilization': 'CPU utilization average. The number of overloaded cores (>' f'{self.CORE_OVERLOAD_THRESH}% load) will be displayed in ' 'parentheses.\n\n' 'in addition, simultaneous multi-threading (SMT), also known\n' 'as Hyper-Threading, is known to potentially cause hitches.\n' 'If SMT is enabled, that will also be flagged as a warning.', 'MemUtilization': 'Physical memory, utilized / total.', 'GpuUtilization': 'GPU utilization. The GPU clock speed is displayed in ' 'parentheses.', 'GpuTemperature': 'GPU temperature in degrees celsius. (Max across all ' 'sensors.)', 'FSO': 'It is recommended to disable Full Screen Optimizations in the\n' 'unreal executable because it has been associated with tearing.\n' 'Only available once the render node process is running. \n' '(Expected value is "no")', 'OsVer': 'Operating system version', }
105 Записывает в self.colnames значение list(HEADER_DATA.keys())
106 Записывает в self.colnamesdisplay значение ["" if name == 'Connected' else name for name in self.colnames]
107 Записывает в self.tooltips значение list(HEADER_DATA.values())
110 Записывает в self.icon_unconnected значение QIcon(":/icons/images/status_blank_disabled.png")
111 Записывает в self.icon_connected значение QIcon(":/icons/images/status_cyan.png")
112 Записывает в self.icon_running значение QIcon(":/icons/images/status_orange.png")
```

<a id="sym-2113431"></a>

## color_for_column

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 114 · function

```
color_for_column(self, colname, value, data, is_program_running: bool)
```

AST · строки 114–149

```
115 Операция — ''' Returns the background color for the given cell '''
116 Если data['Connected'].lower() == 'no'
117   Возвращает self.BG_COLOR_NORMAL
119 Если colname == 'PresentMode'
120   Записывает в ok_values значение [ 'Hardware Composed: Independent Flip', 'Hardware: Independent Flip', ]
124   Записывает в is_good значение (not is_program_running) or any(ok_value in value for ok_value in ok_values)
125   Возвращает self.BG_COLOR_NORMAL if is_good else self.BG_COLOR_WARNING
127 Если colname == 'Gpus'
128   Записывает в is_synced значение ('Synced' in value) and ('Free' not in value)
129   Возвращает self.BG_COLOR_NORMAL if is_synced else self.BG_COLOR_WARNING
131 Если colname == 'InFocus'
132   Записывает в is_good значение (not is_program_running) or ('yes' in value)
133   Возвращает self.BG_COLOR_NORMAL if is_good else self.BG_COLOR_WARNING
135 Если colname == 'FSO'
136   Записывает в is_good значение (not is_program_running) or ('no' in value)
137   Возвращает self.BG_COLOR_NORMAL if is_good else self.BG_COLOR_WARNING
139 Если colname == 'Displays'
140   Записывает в is_normal значение (('Follower' in value or 'Leader' in value) and ('Unsynced' not in value))
142   Возвращает self.BG_COLOR_NORMAL if is_normal else self.BG_COLOR_WARNING
144 Если colname == 'CpuUtilization'
146   Записывает в no_caveats значение '(' not in value
147   Возвращает self.BG_COLOR_NORMAL if no_caveats else self.BG_COLOR_WARNING
149 Возвращает self.BG_COLOR_NORMAL
```

<a id="sym-2113432"></a>

## friendly_osver

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 151 · function

```
friendly_osver(self, device)
```

AST · строки 151–197

```
152 Операция — ''' Returns a display-friendly string for the device OS version '''
153 Если device.os_version_label.startswith('Windows')
154   Защищённый блок — try: # Destructuring according to FWindowsPlatformMisc::GetOSVersion # (ex: "10.0.19041.1.256.64bit")
157     Обновляет [major, minor, build, product_type, suite_mask, arch] операцией = \ с device.os_version_number.split('.')
160     Если major == '10' and minor == '0'
165       Записывает в BUILD_TO_SDK_VERSION значение { '19044': '21H2', '19043': '21H1', '19042': '20H2', '19041': '2004', '18363': '1909', '17763': '1809', '17134': '1803', '14393': '1607', '10240': '1507', }
177       Записывает в sdk_version значение BUILD_TO_SDK_VERSION.get(build)
178       Если sdk_version
179         Возвращает f'Windows 10, version {sdk_version}'
181     Обработчик исключения — except ValueError: # Mismatched count of splits vs. destructure
183       Операция — pass
186 Записывает в friendly значение device.os_version_label
188 Если device.os_version_label_sub != ''
189   Обновляет friendly операцией += с " " + device.os_version_label_sub
191 Если device.os_version_number != ''
192   Обновляет friendly операцией += с " " + device.os_version_number
194 Если friendly == ''
195   Записывает в friendly значение self.DATA_MISSING
197 Возвращает friendly
```

<a id="sym-2113433"></a>

## reset_device_data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 199 · function

```
reset_device_data(self, device, data)
```

AST · строки 199–210

```
200 Операция — ''' Sets device data to unconnected state '''
201 Цикл — for colname in self.colnames
202   Записывает в data[colname] значение self.DATA_MISSING
204 Записывает в data['Host'] значение str(device.address)
205 Записывает в data['Node'] значение device.name
206 Обновляет data['Connected'] операцией = \ с 'yes' if device.is_connected_and_authenticated() else 'no'
210 Записывает в data['TimeLastFlipGlitch'] значение time.time()
```

<a id="sym-2113434"></a>

## added_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 212 · function

```
added_device(self, device)
```

AST · строки 212–226

```
213 Операция — ''' Called by the plugin when a new nDisplay device has been added. '''
214 Записывает в data значение {}
216 Вызывает self.reset_device_data(device, data)
217 Записывает в self.devicedatas[device.device_hash] значение { 'device': device, 'data': data, 'time_last_update': 0, 'stale': True }
223 Вызывает self.rebuild_table()
226 Вызывает self.update_polling_timer()
```

<a id="sym-2113435"></a>

## get_col_count

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 228 · function

```
int get_col_count(self)
```

AST · строки 228–230

```
229 Операция — ''' Returns the number of columns that the table should have.'''
230 Возвращает len(self.colnames)
```

<a id="sym-2113436"></a>

## get_row_count

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 232 · function

```
int get_row_count(self)
```

AST · строки 232–236

```
233 Операция — ''' Returns the number of rows that the table should have.
    It is based on the number of devices that have been added.
    '''
236 Возвращает len(self.devicedatas)
```

<a id="sym-2113437"></a>

## rebuild_table

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 238 · function

```
None rebuild_table(self)
```

AST · строки 238–246

```
239 Операция — ''' Rebuilds all the table items from scratch. '''
240 Вызывает self.setColumnCount(self.get_col_count())
241 Вызывает self.setRowCount(self.get_row_count())
242 Вызывает self.rebuild_headers()
245 Цикл — for row in range(self.get_row_count())
246   Вызывает self.refresh_display_for_row(row)
```

<a id="sym-2113438"></a>

## rebuild_headers

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 248 · function

```
None rebuild_headers(self)
```

AST · строки 248–260

```
249 Операция — ''' Repopulates from scratch the header items.'''
251 Вызывает self.setHorizontalHeaderLabels(self.colnamesdisplay)
254 Цикл — for col in range(self.get_col_count())
255   Вызывает self.setHeaderData( col, Qt.Orientation.Horizontal, self.tooltips[col], Qt.ItemDataRole.ToolTipRole )
```

<a id="sym-2113439"></a>

## removed_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 262 · function

```
removed_device(self, device)
```

AST · строки 262–267

```
263 Операция — ''' Called by the plugin when an nDisplay device has been removed. '''
264 Вызывает self.devicedatas.pop(device.device_hash)
266 Вызывает self.rebuild_table()
267 Вызывает self.update_polling_timer()
```

<a id="sym-2113440"></a>

## update_polling_timer

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 269 · function

```
None update_polling_timer(self)
```

AST · строки 269–297

```
270 Операция — ''' Re-calculates what the polling timer should be set to.'''
272 Записывает в devs значение [devicedata['device'] for devicedata in self.devicedatas.values()]
275 Если len(devs) == 0
276   Вызывает self.timer.stop()
277   Завершает вызов без значения
279 Записывает в num_pollable_nodes значение sum(1 for dev in devs if self.can_poll_device(dev))
282 Если num_pollable_nodes
283   Записывает в min_ms_between_nodes значение 250
284   Записывает в min_ms_roundtrip значение 1000
286   Записывает в polling_period_ms значение max(min_ms_roundtrip / num_pollable_nodes, min_ms_between_nodes)
288   Записывает в self.roundtrip_polling_period_ms значение num_pollable_nodes * polling_period_ms
291   Вызывает self.timer.setInterval(polling_period_ms)
292 Иначе
293   Записывает в maintenance_timer_tick_ms значение 2000
294   Вызывает self.timer.setInterval(maintenance_timer_tick_ms)
296 Если not self.timer.isActive()
297   Вызывает self.timer.start()
```

<a id="sym-2113441"></a>

## handle_stale_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 299 · function

```
handle_stale_device(self, devicedata, deviceIdx)
```

AST · строки 299–323

```
300 Операция — '''
    Detects if the device is stale, and resets the data if so as to not
    mislead the user.
    '''
305 Если devicedata['stale']
306   Завершает вызов без значения
309 Обновляет time_elapsed_since_last_update операцией = \ с time.time() - devicedata['time_last_update']
312 Записывает в timeout_factor значение 4
313 Записывает в timeout значение timeout_factor * self.roundtrip_polling_period_ms * 1e-3
314 Если time_elapsed_since_last_update < timeout
315   Завершает вызов без значения
318 Вызывает self.reset_device_data(devicedata['device'], devicedata['data'])
319 Записывает в devicedata['stale'] значение True
322 Записывает в row значение deviceIdx
323 Вызывает self.refresh_display_for_row(row)
```

<a id="sym-2113442"></a>

## handle_connection_change

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 325 · function

```
handle_connection_change(self, devicedata, deviceIdx)
```

AST · строки 325–349

```
326 Операция — '''
    Detects if device connection changed and notifies the UI if a
    disconnection happens.
    '''
330 Записывает в device значение devicedata['device']
331 Записывает в data значение devicedata['data']
333 Записывает в is_connected значение device.is_connected_and_authenticated()
334 Записывает в was_connected значение True if data['Connected'] == 'yes' else False
336 Записывает в data['Connected'] значение 'yes' if is_connected else 'no'
338 Если was_connected != is_connected
339   Если is_connected
341     Вызывает self.poll_sync_status_for_device(device, SyncStatusRequestFlags.all())
342   Иначе
343     Вызывает self.reset_device_data(device, data)
345   Записывает в row значение deviceIdx
346   Вызывает self.refresh_display_for_row(row)
349   Вызывает self.update_polling_timer()
```

<a id="sym-2113443"></a>

## default_program_id

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 351 · function

```
default_program_id(self)
```

AST · строки 351–355

```
352 Операция — ''' Default value for program id when unreal is not running.
    Used for messages that need this argument'''
355 Возвращает '00000000-0000-0000-0000-000000000000'
```

<a id="sym-2113444"></a>

## program_id_from_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 357 · function

```
program_id_from_device(self, device: Device)
```

AST · строки 357–364

```
358 Операция — ''' Returns the program id of the running nDisplay unreal instance '''
359 Защищённый блок — try
360   Записывает в program_id значение device.program_start_queue.running_puuids_named(UnrealJobs.Unreal.value)[-1]
361   Обработчик исключения — except IndexError
362     Записывает в program_id значение self.default_program_id()
364 Возвращает program_id
```

<a id="sym-2113445"></a>

## can_poll_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 366 · function

```
bool can_poll_device(self, device: Device)
```

AST · строки 366–370

```
367 Операция — ''' Returns True if polling this device is allowed. Currently,
    this is based on whether the listener is ready to take commands.'''
370 Возвращает device.is_connected_and_authenticated()
```

<a id="sym-2113446"></a>

## on_device_connected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 373 · function

```
None on_device_connected(self, device: Device)
```

AST · строки 373–389

```
374 Операция — ''' Called when a node has connected to its listener. '''
376 Если threading.current_thread() is not threading.main_thread()
377   Вызывает QtCore.QMetaObject.invokeMethod( self, 'on_device_connected', QtCore.Qt.QueuedConnection, Q_ARG(Device, device) )
383   Завершает вызов без значения
385 Защищённый блок — try
386   Записывает в deviceIdx, devicedata значение self.devicedata_from_device(device)
387   Вызывает self.handle_connection_change(devicedata=devicedata, deviceIdx=deviceIdx)
388   Обработчик исключения — except KeyError
389     Вызывает LOGGER.warning(f"nDisplay Monitor could not find find device {device.name} upon connection")
```

<a id="sym-2113447"></a>

## on_device_disconnected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 392 · function

```
None on_device_disconnected(self, device: Device)
```

AST · строки 392–408

```
393 Операция — ''' Called when a node has disconnected from its listener. '''
395 Если threading.current_thread() is not threading.main_thread()
396   Вызывает QtCore.QMetaObject.invokeMethod( self, 'on_device_disconnected', QtCore.Qt.QueuedConnection, Q_ARG(Device, device) )
402   Завершает вызов без значения
404 Защищённый блок — try
405   Записывает в deviceIdx, devicedata значение self.devicedata_from_device(device)
406   Вызывает self.handle_connection_change(devicedata=devicedata, deviceIdx=deviceIdx)
407   Обработчик исключения — except KeyError
408     Вызывает LOGGER.warning(f"nDisplay Monitor could not find find device {device.name} upon disconnection")
```

<a id="sym-2113448"></a>

## poll_sync_status_for_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 410 · function

```
poll_sync_status_for_device(self, device: Device, request_flags: SyncStatusRequestFlags)
```

AST · строки 410–425

```
411 Операция — ''' Polls sync status for the given device '''
414 Если not self.can_poll_device(device)
415   Завершает вызов без значения
419 Записывает в program_id значение self.program_id_from_device(device)
421 Записывает в _, msg значение message_protocol.create_get_sync_status_message( program_id, request_flags)
425 Вызывает device.unreal_client.send_message(msg)
```

<a id="sym-2113449"></a>

## poll_sync_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 427 · function

```
None poll_sync_status(self, request_flags: SyncStatusRequestFlags, all=False)
```

AST · строки 427–456

```
428 Операция — ''' Polls sync status for all nDisplay devices in round robin '''
430 Записывает в numdevs значение len(self.devicedatas)
432 Цикл — for _ in range(numdevs)
433   Если self._next_roundrobin_poll_deviceIdx >= numdevs
434     Записывает в self._next_roundrobin_poll_deviceIdx значение 0
437   Записывает в deviceIdx значение self._next_roundrobin_poll_deviceIdx
438   Записывает в devicedata значение next(islice(self.devicedatas.values(), deviceIdx, deviceIdx + 1))
439   Обновляет self._next_roundrobin_poll_deviceIdx операцией += с 1
440   Записывает в device значение devicedata['device']
446   Вызывает self.handle_connection_change(devicedata, deviceIdx)
449   Вызывает self.handle_stale_device(devicedata, deviceIdx)
452   Если self.can_poll_device(device)
454     Вызывает self.poll_sync_status_for_device(device, request_flags)
455     Если not all
456       Завершает вызов без значения
```

<a id="sym-2113450"></a>

## poll_variable_sync_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 458 · function

```
None poll_variable_sync_status(self)
```

AST · строки 458–475

```
459 Операция — ''' Poll sync status but only include items that may change and that are
    not likely to cause hitches in the target machine. '''
462 Записывает в request_flags значение SyncStatusRequestFlags.all()
466 Обновляет request_flags операцией &= с ~SyncStatusRequestFlags.SyncTopos
467 Обновляет request_flags операцией &= с ~SyncStatusRequestFlags.MosaicTopos
468 Обновляет request_flags операцией &= с ~SyncStatusRequestFlags.DriverInfo
470 Если not self.poll_gpu_stats
471   Обновляет request_flags операцией &= с ~SyncStatusRequestFlags.GpuCoreClockKhz
472   Обновляет request_flags операцией &= с ~SyncStatusRequestFlags.GpuTemperature
473   Обновляет request_flags операцией &= с ~SyncStatusRequestFlags.GpuUtilization
475 Вызывает self.poll_sync_status(request_flags)
```

<a id="sym-2113451"></a>

## devicedata_from_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 477 · function

```
devicedata_from_device(self, device)
```

AST · строки 477–484

```
478 Операция — ''' Retrieves the devicedata and index for given device '''
479 Цикл — for device_idx, hash_devicedata in enumerate(self.devicedatas.items())
480   Записывает в device_hash, devicedata значение hash_devicedata[0], hash_devicedata[1]
481   Если device_hash == device.device_hash
482     Возвращает (device_idx, devicedata)
484 Выбрасывает исключение — raise KeyError
```

<a id="sym-2113452"></a>

## populate_sync_data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 486 · function

```
populate_sync_data(self, devicedata, message)
```

AST · строки 486–726

```
487 Операция — '''
    Populates model data with message contents, which comes from 'get sync data' command.
    '''
492 Записывает в data значение devicedata['data']
493 Записывает в device значение devicedata['device']
495 Записывает в request_flags значение SyncStatusRequestFlags(message['request_flags'])
496 Записывает в sync_status значение message['syncStatus']
501 Если SyncStatusRequestFlags.SyncTopos in request_flags
502   Записывает в sync_topos значение sync_status['syncTopos']
505   Записывает в gpus значение []
507   Цикл — for sync_topo in sync_topos
508     Записывает в gpu_sync_oks значение [gpu['bIsSynced'] for gpu in sync_topo['syncGpus']]
509     Записывает в gpu_syncs значение map(lambda x: "Synced" if x else 'Free', gpu_sync_oks)
510     Вызывает gpus.append('%s' % (', '.join(gpu_syncs)))
512   Записывает в data['Gpus'] значение '\n'.join(gpus) if len(gpus) > 0 else self.DATA_MISSING
515   Записывает в displays значение []
517   Записывает в bpc_strings значение {1: 6, 2: 8, 3: 10, 4: 12, 5: 16}
519   Цикл — for sync_topo in sync_topos
520     Записывает в display_sync_states значение [ f"{syncDisplay['syncState']}" f"({bpc_strings.get(syncDisplay['bpc'], '??')}bpc)" for syncDisplay in sync_topo['syncDisplays']]
524     Вызывает displays.append(', '.join(display_sync_states))
526   Если len(displays) > 0
527     Записывает в data['Displays'] значение '\n'.join(displays)
528   Иначе
529     Записывает в data['Displays'] значение self.DATA_MISSING
532   Обновляет refresh_rates операцией = \ с [f"{syncTopo['syncStatusParams']['refreshRate']*1e-4:.3f}" for syncTopo in sync_topos]
536   Если len(refresh_rates) > 0
537     Записывает в data['Fps'] значение '\n'.join(refresh_rates)
538   Иначе
539     Записывает в data['Fps'] значение self.DATA_MISSING
542   Записывает в house_fpss значение [syncTopo['syncStatusParams']['houseSyncIncoming']*1e-4 for syncTopo in sync_topos]
544   Записывает в house_syncs значение [syncTopo['syncStatusParams']['bHouseSync'] for syncTopo in sync_topos]
546   Записывает в house_sync_fpss значение list( map( lambda x: f"{x[1]:.3f}" if x[0] else 'no', zip(house_syncs, house_fpss) ) )
553   Если len(house_sync_fpss) > 0
554     Записывает в data['HouseSync'] значение '\n'.join(house_sync_fpss)
555   Иначе
556     Записывает в data['HouseSync'] значение self.DATA_MISSING
559   Записывает в source_str значение {0: 'Vsync', 1: 'House'}
560   Записывает в sync_sources значение [sync_topo['syncControlParams']['source'] for sync_topo in sync_topos]
562   Записывает в sync_sources значение [source_str.get(sync_source, 'Unknown') for sync_source in sync_sources]
564   Записывает в bInternalSecondaries значение [ sync_topo['syncStatusParams']['bInternalSecondary'] for sync_topo in sync_topos]
568   Записывает в sync_followers значение []
570   Цикл — for i in range(len(sync_sources))
571     Если bInternalSecondaries[i] and sync_sources[i] == 'Vsync'
572       Вызывает sync_followers.append('Vsync(daisy)')
573     Иначе
574       Вызывает sync_followers.append(sync_sources[i])
576   Если len(sync_followers) > 0
577     Записывает в data['SyncSource'] значение '\n'.join(sync_followers)
578   Иначе
579     Записывает в data['SyncSource'] значение self.DATA_MISSING
584 Если SyncStatusRequestFlags.MosaicTopos in request_flags
585   Записывает в mosaic_topos значение sync_status['mosaicTopos']
587   Записывает в mosaic_topo_lines значение []
589   Цикл — for mosaic_topo in mosaic_topos
590     Записывает в display_settings значение mosaic_topo['displaySettings']
591     Записывает в width_per_display значение display_settings['width']
592     Записывает в height_per_display значение display_settings['height']
594     Записывает в width значение mosaic_topo['columns'] * width_per_display
595     Записывает в height значение mosaic_topo['rows'] * height_per_display
599     Записывает в line значение f"{width}x{height} {display_settings['bpp']}bpp"
600     Вызывает mosaic_topo_lines.append(line)
602   Записывает в data['Mosaics'] значение '\n'.join(mosaic_topo_lines)
607 Если SyncStatusRequestFlags.FlipModeHistory in request_flags
608   Записывает в flip_history значение sync_status['flipModeHistory']
610   Если len(flip_history) > 0
611     Записывает в data['PresentMode'] значение flip_history[-1]
614   Если len(set(flip_history)) > 1
615     Записывает в data['PresentMode'] значение 'GLITCH!'
616     Записывает в data['TimeLastFlipGlitch'] значение time.time()
619   Если data['PresentMode'] != self.DATA_MISSING
620     Записывает в time_since_flip_glitch значение time.time() - data['TimeLastFlipGlitch']
623     Если time_since_flip_glitch < 1*60
624       Записывает в data['PresentMode'] значение data['PresentMode'].split('\n')[0] \ + '\n' + str(int(time_since_flip_glitch))
628 Если SyncStatusRequestFlags.PidInFocus in request_flags
629   Записывает в data['InFocus'] значение 'no'
630   Цикл — for prg in device.program_start_queue.running_programs_named(UnrealJobs.Unreal.value)
631     Если prg.pid and prg.pid == sync_status['pidInFocus']
632       Записывает в data['InFocus'] значение 'yes'
633       Выходит из ближайшего цикла или switch — break
636 Если SyncStatusRequestFlags.ProgramLayers in request_flags
637   Записывает в layers значение '\n'.join([layer for layer in sync_status['programLayers'][1:]])
638   Если 'DISABLEDXMAXIMIZEDWINDOWEDMODE' in layers
639     Записывает в data['FSO'] значение 'no'
640   Иначе, если len(device.program_start_queue.running_programs_named(UnrealJobs.Unreal.value))
641     Записывает в data['FSO'] значение 'yes'
642   Иначе
643     Записывает в data['FSO'] значение 'n/a'
646 Если SyncStatusRequestFlags.DriverInfo in request_flags
647   Защищённый блок — try
648     Записывает в driver значение sync_status['driverVersion']
649     Записывает в data['Driver'] значение f'{int(driver/100)}.{driver % 100}'
650     Обработчик исключения — except (KeyError, TypeError)
651       Записывает в data['Driver'] значение self.DATA_MISSING
654 Если SyncStatusRequestFlags.Taskbar in request_flags
655   Записывает в data['Taskbar'] значение sync_status.get('taskbar', self.DATA_MISSING)
658 Записывает в data['OsVer'] значение self.friendly_osver(device)
661 Если SyncStatusRequestFlags.CpuUtilization in request_flags
662   Защищённый блок — try
663     Записывает в num_cores значение len(sync_status['cpuUtilization'])
664     Записывает в num_overloaded_cores значение 0
665     Записывает в cpu_load_avg значение 0.0
666     Цикл — for core_load in sync_status['cpuUtilization']
667       Обновляет cpu_load_avg операцией += с float(core_load) * (1.0 / num_cores)
668       Если core_load > self.CORE_OVERLOAD_THRESH
669         Обновляет num_overloaded_cores операцией += с 1
671     Записывает в data['CpuUtilization'] значение f"{cpu_load_avg:.0f}%"
672     Если num_overloaded_cores > 0
673       Обновляет data['CpuUtilization'] операцией += с f' ({num_overloaded_cores} cores >' \ f' {self.CORE_OVERLOAD_THRESH}%)'
676     Если device.processor_smt
677       Обновляет data['CpuUtilization'] операцией += с ' (SMT ENABLED)'
678     Обработчик исключения — except (KeyError, ValueError)
679       Записывает в data['CpuUtilization'] значение self.DATA_MISSING
682 Если SyncStatusRequestFlags.AvailablePhysicalMemory in request_flags
683   Защищённый блок — try
684     Записывает в gb значение 1024 * 1024 * 1024
685     Записывает в mem_total значение device.total_phys_mem
686     Записывает в mem_avail значение sync_status.get('availablePhysicalMemory', 0)
687     Записывает в mem_utilized значение mem_total - mem_avail
688     Обновляет data['MemUtilization'] операцией = \ с f'{mem_utilized/gb:.1f} / {mem_total/gb:.0f} GB'
690     Обработчик исключения — except TypeError
691       Записывает в data['MemUtilization'] значение self.DATA_MISSING
693 Если self.poll_gpu_stats
696   Если (SyncStatusRequestFlags.GpuUtilization | SyncStatusRequestFlags.GpuCoreClockKhz) in request_flags
697     Защищённый блок — try
698       Записывает в gpu_stats значение list(map( lambda x: f"#{x[0]}: {x[1]:.0f}% ({x[2] / 1000:.0f} MHz)", zip(count(), sync_status['gpuUtilization'], sync_status['gpuCoreClocksKhz'])))
703       Если len(gpu_stats) > 0
704         Записывает в data['GpuUtilization'] значение '\n'.join(gpu_stats)
705       Иначе
706         Записывает в data['GpuUtilization'] значение self.DATA_MISSING
707       Обработчик исключения — except (KeyError, TypeError)
708         Записывает в data['GpuUtilization'] значение self.DATA_MISSING
711   Если SyncStatusRequestFlags.GpuTemperature in request_flags
712     Защищённый блок — try
713       Записывает в temps значение [t if t != -2147483648 else self.DATA_MISSING for t in sync_status['gpuTemperature']]
715       Если len(temps) > 0
716         Записывает в data['GpuTemperature'] значение '\n'.join( map(lambda x: f"#{x[0]}: {x[1]}° C", zip(count(), temps)))
718       Иначе
719         Записывает в data['GpuTemperature'] значение self.DATA_MISSING
720       Обработчик исключения — except (KeyError, TypeError)
721         Записывает в data['GpuTemperature'] значение self.DATA_MISSING
722 Иначе
725   Записывает в data['GpuTemperature'] значение 'n/a'
726   Записывает в data['GpuUtilization'] значение 'n/a'
```

<a id="sym-2113453"></a>

## on_get_sync_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 728 · function

```
on_get_sync_status(self, device, message)
```

AST · строки 728–754

```
729 Операция — '''
    Called when the listener has sent a message with the sync status
    '''
732 Защищённый блок — try
733   Если message['bAck'] is False
734     Завершает вызов без значения
735   Обработчик исключения — except KeyError
736     Вызывает LOGGER.error('Error parsing "get sync status" (missing "bAck")')
737     Завершает вызов без значения
740 Записывает в deviceIdx, devicedata значение self.devicedata_from_device(device)
741 Записывает в devicedata['time_last_update'] значение time.time()
742 Записывает в devicedata['stale'] значение False
744 Защищённый блок — try
745   Вызывает self.populate_sync_data(devicedata=devicedata, message=message)
746   Обработчик исключения — except (KeyError, ValueError)
747     Вызывает LOGGER.error( 'Error parsing "get sync status" message and populating' 'model data\n\n=== Traceback BEGIN ===\n' f'{traceback.format_exc()}=== Traceback END ===\n')
751     Завершает вызов без значения
753 Записывает в row значение deviceIdx
754 Вызывает self.refresh_display_for_row(row)
```

<a id="sym-2113454"></a>

## try_issue_console_exec

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 756 · function

```
try_issue_console_exec(self, exec_str, executor='')
```

AST · строки 756–769

```
757 Операция — ''' Issues a console exec to the cluster '''
758 Записывает в devices значение [devicedata['device'] for devicedata in self.devicedatas.values()]
761 Если len(devices)
762   Защищённый блок — try
763     Вызывает devices[0].console_exec_cluster(devices, exec_str, executor)
764     Возвращает True
765     Обработчик исключения — except Exception as exc
766       Вызывает LOGGER.warning(f'Could not issue console exec ({exc})', exc_info=exc)
769 Возвращает False
```

<a id="sym-2113455"></a>

## make_default_table_item

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 771 · function

```
make_default_table_item(self)
```

AST · строки 771–775

```
772 Операция — ''' Creates a standard table item with default configuration '''
773 Записывает в item значение QStandardItem()
774 Вызывает item.setFlags(item.flags() & ~QtCore.Qt.ItemIsEditable & ~QtCore.Qt.ItemIsSelectable)
775 Возвращает item
```

<a id="sym-2113456"></a>

## refresh_display_for_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 777 · function

```
refresh_display_for_row(self, row: int)
```

AST · строки 777–838

```
778 Операция — ''' Refreshes the data displayed in the given row. Zero-based index. '''
780 Записывает в _, devicedata значение list(self.devicedatas.items())[row]
781 Записывает в device значение devicedata['device']
782 Записывает в data значение devicedata['data']
783 Записывает в is_program_running значение self.program_id_from_device(device) != self.default_program_id()
785 Если data['Connected'].lower() == 'yes'
786   Записывает в is_connected значение True
787 Иначе
788   Записывает в is_connected значение False
791 Цикл — for col, colname in enumerate(self.colnames)
793   Записывает в item значение self.item(row, col)
795   Если not item
796     Записывает в item значение self.make_default_table_item()
797     Вызывает self.setItem(row, col, item)
800   Записывает в value значение data[colname]
801   Вызывает item.setText(value)
804   Записывает в bg_color значение self.color_for_column( colname=colname, value=value, data=data, is_program_running=is_program_running )
811   Вызывает item.setBackground(bg_color)
814   Если is_connected
815     Вызывает item.setForeground(self.FG_COLOR_NORMAL)
816   Иначе
817     Вызывает item.setForeground(self.FG_COLOR_DISCONNECTED)
820   Если colname == 'Connected'
821     Записывает в icon значение self.icon_unconnected
823     Если value.lower() == 'yes'
824       Если is_program_running
825         Записывает в icon значение self.icon_running
826       Иначе
827         Записывает в icon значение self.icon_connected
829     Вызывает item.setIcon(icon)
830     Вызывает item.setText("")
833   Если colname in ('CpuUtilization', 'GpuUtilization')
834     Записывает в alignment значение Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter
835   Иначе
836     Записывает в alignment значение Qt.AlignmentFlag.AlignCenter
838   Вызывает item.setTextAlignment(alignment)
```

<a id="sym-2113457"></a>

## update_device_name_and_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 840 · function

```
update_device_name_and_address(self, in_device: Device)
```

AST · строки 840–857

```
841 Операция — ''' Refeshes the node names and addresses displayed in the table '''
843 Цикл — for deviceIdx, devicedata in enumerate(self.devicedatas.values())
844   Записывает в device значение devicedata['device']
847   Если in_device.device_hash == device.device_hash
850     Записывает в data значение devicedata['data']
851     Записывает в data['Host'] значение str(device.address)
852     Записывает в data['Node'] значение device.name
855     Записывает в row значение deviceIdx
856     Вызывает self.refresh_display_for_row(row)
857     Завершает вызов без значения
```

<a id="sym-2113458"></a>

## on_refresh_table_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 860 · function

```
on_refresh_table_clicked(self)
```

AST · строки 860–870

```
861 Операция — ''' Refreshes the data in the table, which involves sending commands to
    the devices.'''
864 Цикл — for devicedata in self.devicedatas.values()
865   Записывает в device значение devicedata['device']
866   Вызывает device.refresh_mosaics()
867   Вызывает self.update_device_name_and_address(device)
870 Вызывает self.poll_sync_status(SyncStatusRequestFlags.all(), all=True)
```

<a id="sym-2113459"></a>

## on_disable_fso_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 873 · function

```
on_disable_fso_clicked(self)
```

AST · строки 873–881

```
874 Операция — ''' Tries to force the correct UnrealEditor.exe flags '''
875 Цикл — for devicedata in self.devicedatas.values()
876   Записывает в device значение devicedata['device']
877   Записывает в data значение devicedata['data']
880   Если data['FSO'] != 'no'
881     Вызывает device.disable_fso()
```

<a id="sym-2113460"></a>

## on_soft_kill_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 884 · function

```
on_soft_kill_clicked(self)
```

AST · строки 884–893

```
885 Операция — ''' Kills the cluster by sending a message to the primary. '''
886 Записывает в devices значение [devicedata['device'] for devicedata in self.devicedatas.values()]
889 Если len(devices)
890   Защищённый блок — try
891     Вызывает devices[0].soft_kill_cluster(devices)
892     Обработчик исключения — except Exception
893       Вызывает LOGGER.warning("Could not soft kill cluster")
```

<a id="sym-2113461"></a>

## on_minimize_windows_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 896 · function

```
on_minimize_windows_clicked(self)
```

AST · строки 896–900

```
897 Операция — ''' Tries to minimize all windows in the nodes. '''
898 Цикл — for devicedata in self.devicedatas.values()
899   Записывает в device значение devicedata['device']
900   Вызывает device.minimize_windows()
```

<a id="sym-2113462"></a>

## on_gpu_stats_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor.py, строка 903 · function

```
on_gpu_stats_toggled(self, state: int)
```

AST · строки 903–908

```
904 Операция — ''' Called when the GPU Stats checkbox is toggled. We update the state variable accordingly. '''
905 Если state == Qt.Checked.value
906   Записывает в self.poll_gpu_stats значение True
907 Иначе
908   Записывает в self.poll_gpu_stats значение False
```

<a id="sym-2113463"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 18 · function

```
__init__(self, parent: QWidget, monitor: nDisplayMonitor)
```

AST · строки 18–33

```
19 Вызывает QWidget.__init__(self, parent)
21 Записывает в self.monitor значение monitor
25 Записывает в self.exec_history значение OrderedDict[str, str]()
27 Записывает в self.cmb_console_exec значение QComboBox()
28 Записывает в self.exec_model значение QSortFilterProxyModel(self.cmb_console_exec)
29 Записывает в self.exec_completer значение QCompleter(self.exec_model)
31 Записывает в layout значение QVBoxLayout(self)
32 Вызывает layout.addLayout(self.create_button_row_layout())
33 Вызывает layout.addWidget(self.create_table_view())
```

<a id="sym-2113464"></a>

## create_button_row_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 35 · function

```
QHBoxLayout create_button_row_layout(self)
```

AST · строки 35–113

```
36 Записывает в layout_buttons значение QHBoxLayout()
39 Вызывает self.cmb_console_exec.setEditable(True)
40 Вызывает self.cmb_console_exec.setInsertPolicy( QComboBox.NoInsert)
42 Вызывает self.cmb_console_exec.lineEdit().returnPressed.connect( self.on_console_return_pressed)
44 Записывает в size значение QSizePolicy(QSizePolicy.Preferred, QSizePolicy.Preferred)
45 Вызывает size.setHorizontalStretch(3)
46 Вызывает self.cmb_console_exec.setSizePolicy(size)
47 Вызывает self.cmb_console_exec.setMinimumWidth(150)
50 Вызывает self.exec_model.setFilterCaseSensitivity(Qt.CaseInsensitive)
51 Вызывает self.exec_model.setSourceModel(self.cmb_console_exec.model())
52 Вызывает self.exec_completer.setCompletionMode(QCompleter.PopupCompletion)
53 Вызывает self.exec_completer.popup().setItemDelegate(QStyledItemDelegate())
54 Вызывает self.exec_completer.activated.connect( lambda: self.try_issue_console_exec(), Qt.QueuedConnection)
57 Вызывает self.cmb_console_exec.setCompleter(self.exec_completer)
58 Вызывает self.cmb_console_exec.lineEdit().textEdited.connect( self.exec_model.setFilterFixedString)
61 Записывает в btn_console_exec значение QPushButton('Exec')
62 Вызывает btn_console_exec.setToolTip( 'Issues a console command via nDisplay cluster event')
64 Вызывает btn_console_exec.clicked.connect( lambda: self.try_issue_console_exec())
70 Записывает в btn_refresh_table значение QPushButton('Refresh Table')
71 Вызывает btn_refresh_table.setToolTip( 'Updates the cached mosaic topologies.')
73 Вызывает btn_refresh_table.clicked.connect( self.monitor.on_refresh_table_clicked)
78 Записывает в btn_disable_fso значение QPushButton('Disable FSO')
79 Вызывает btn_disable_fso.setToolTip( 'Disables Full Screen Optimizations on the Unreal Engine executable.' '\nNote: The Remote executable must be running.')
82 Вызывает btn_disable_fso.clicked.connect( self.monitor.on_disable_fso_clicked)
88 Записывает в btn_minimize_windows значение QPushButton('Minimize')
89 Вызывает btn_minimize_windows.setToolTip( 'Minimizes all windows in the nodes.')
91 Вызывает btn_minimize_windows.clicked.connect( self.monitor.on_minimize_windows_clicked)
95 Записывает в chk_gpu_stats значение QCheckBox('GPU Stats')
96 Вызывает chk_gpu_stats.setToolTip( 'GPU Stats add overhead to the remote node that can cause hitches. Only enable when needed.')
98 Вызывает chk_gpu_stats.stateChanged.connect( self.monitor.on_gpu_stats_toggled)
101 Вызывает layout_buttons.addWidget(QLabel('Console:'))
102 Вызывает layout_buttons.addWidget(self.cmb_console_exec)
103 Вызывает layout_buttons.addWidget(btn_console_exec)
104 Вызывает layout_buttons.addStretch(1)
105 Вызывает layout_buttons.addWidget(chk_gpu_stats)
106 Вызывает layout_buttons.addWidget(btn_refresh_table)
108 Если self.monitor.show_disable_fso_btn
109   Вызывает layout_buttons.addWidget(btn_disable_fso)
111 Вызывает layout_buttons.addWidget(btn_minimize_windows)
113 Возвращает layout_buttons
```

<a id="sym-2113465"></a>

## create_table_view

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 115 · function

```
QTableView create_table_view(self)
```

AST · строки 115–133

```
116 Записывает в tableview значение QTableView()
119 Вызывает tableview.setModel(self.monitor)
121 Записывает в size значение QSizePolicy(QSizePolicy.Preferred, QSizePolicy.Preferred)
122 Вызывает size.setHorizontalStretch(1)
123 Вызывает tableview.setSizePolicy(size)
126 Вызывает tableview.horizontalHeader().setSectionResizeMode( QHeaderView.ResizeToContents)
128 Вызывает tableview.horizontalHeader().setStretchLastSection(False)
129 Вызывает tableview.verticalHeader().setSectionResizeMode( QHeaderView.ResizeToContents)
131 Вызывает tableview.verticalHeader().setVisible(False)
133 Возвращает tableview
```

<a id="sym-2113466"></a>

## on_console_return_pressed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 135 · function

```
on_console_return_pressed(self)
```

AST · строки 135–139

```
137 Записывает в is_completion значение self.exec_completer.popup().currentIndex().isValid()
138 Если not is_completion
139   Вызывает self.try_issue_console_exec()
```

<a id="sym-2113467"></a>

## try_issue_console_exec

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 141 · function

```
try_issue_console_exec(self, exec_str: Optional[str] = None)
```

AST · строки 141–152

```
142 Если exec_str is None
143   Записывает в exec_str значение self.cmb_console_exec.currentText().strip()
145 Если not exec_str
146   Завершает вызов без значения
148 Вызывает self.update_exec_history(exec_str)
149 Записывает в issued значение self.monitor.try_issue_console_exec(exec_str)
150 Если issued
151   Вызывает self.cmb_console_exec.clearEditText()
152   Вызывает self.cmb_console_exec.setCurrentIndex(-1)
```

<a id="sym-2113468"></a>

## update_exec_history

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 154 · function

```
update_exec_history(self, exec_str: str)
```

AST · строки 154–168

```
155 Операция — ''' Invoked when a command is executed, either adding or moving to most recent '''
157 Записывает в exec_str_lower значение exec_str.lower()
158 Если exec_str_lower in self.exec_history
159   Операция — del self.exec_history[exec_str_lower]
160 Записывает в self.exec_history[exec_str_lower] значение exec_str
162 Записывает в MAX_HISTORY_ENTRIES значение 30
163 Если len(self.exec_history) > MAX_HISTORY_ENTRIES
164   Вызывает self.exec_history.popitem(last=False)
166 Вызывает self._rebuild_console_exec_items()
168 Вызывает self.signal_exec_history_changed.emit()
```

<a id="sym-2113469"></a>

## replace_exec_history

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 170 · function

```
replace_exec_history(self, history: list[str])
```

AST · строки 170–177

```
171 Операция — ''' Can be used to restore the history model from a persisted version. '''
172 Записывает в self.exec_history значение OrderedDict({ exec.lower(): exec for exec in history })
177 Вызывает self._rebuild_console_exec_items()
```

<a id="sym-2113470"></a>

## _rebuild_console_exec_items

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_monitor_ui.py, строка 179 · function

```
_rebuild_console_exec_items(self)
```

AST · строки 179–182

```
181 Вызывает self.cmb_console_exec.clear()
182 Вызывает self.cmb_console_exec.addItems(list(reversed(self.exec_history.values())))
```

<a id="sym-2113471"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 22 · function

```
__init__(self, parent, name='', command='')
```

AST · строки 22–54

```
23 Вызывает super().__init__(parent)
25 Вызывает self.setWindowTitle('Custom Command' if not name else 'Edit Custom Command')
26 Вызывает self.setMinimumWidth(400)
29 Записывает в layout значение QVBoxLayout(self)
32 Записывает в form_layout значение QFormLayout()
35 Записывает в self.name_edit значение QLineEdit(name)
36 Вызывает self.name_edit.setPlaceholderText('e.g. Trigger Event')
37 Вызывает form_layout.addRow('Name:', self.name_edit)
40 Записывает в self.command_edit значение QLineEdit(command)
41 Вызывает self.command_edit.setPlaceholderText('e.g. ke * MyBlueprintCustomEventName')
42 Вызывает self.command_edit.setToolTip('Console command to execute on the nDisplay cluster')
43 Вызывает form_layout.addRow('Command:', self.command_edit)
45 Вызывает layout.addLayout(form_layout)
48 Записывает в self.button_box значение QDialogButtonBox( QDialogButtonBox.Ok | QDialogButtonBox.Cancel, parent=self )
52 Вызывает self.button_box.accepted.connect(self.validate_and_accept)
53 Вызывает self.button_box.rejected.connect(self.reject)
54 Вызывает layout.addWidget(self.button_box)
```

<a id="sym-2113472"></a>

## validate_and_accept

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 56 · function

```
validate_and_accept(self)
```

AST · строки 56–64

```
57 Операция — '''Validates input and accepts dialog'''
58 Если not self.name_edit.text().strip()
59   Вызывает QMessageBox.warning(self, 'Invalid Input', 'Please enter a name to use for the button label.')
60   Завершает вызов без значения
61 Если not self.command_edit.text().strip()
62   Вызывает QMessageBox.warning(self, 'Invalid Input', 'Please enter a command to execute.')
63   Завершает вызов без значения
64 Вызывает self.accept()
```

<a id="sym-2113473"></a>

## get_values

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 66 · function

```
get_values(self)
```

AST · строки 66–68

```
67 Операция — '''Returns the entered name and command'''
68 Возвращает self.name_edit.text().strip(), self.command_edit.text().strip()
```

<a id="sym-2113474"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 80 · function

```
__init__(self, parent: QWidget, plugin_ndisplay)
```

AST · строки 80–132

```
81 Вызывает QWidget.__init__(self, parent)
83 Записывает в self.plugin_ndisplay значение plugin_ndisplay
86 Записывает в layout значение QVBoxLayout(self)
87 Вызывает layout.setSpacing(10)
90 Записывает в media_profile_group значение self.create_media_profile_section()
91 Вызывает layout.addWidget(media_profile_group)
94 Записывает в livelink_preset_group значение self.create_livelink_preset_section()
95 Вызывает layout.addWidget(livelink_preset_group)
98 Записывает в custom_commands_group значение self.create_custom_commands_section()
99 Вызывает layout.addWidget(custom_commands_group)
102 Вызывает layout.addStretch()
105 Вызывает QtWidgets.QApplication.clipboard().dataChanged.connect( self.on_clipboard_changed)
109 Вызывает DeviceUnreal.static_signals.clipboard_assets_added_signal.connect( self.on_assets_added_via_clipboard)
113 Вызывает DeviceUnreal.static_signals.project_assets_updated_signal.connect( self.on_project_assets_updated)
117 Вызывает self.plugin_ndisplay.csettings['ndisplay_config_file'].signal_setting_changed.connect( self.on_config_changed)
121 Вызывает self.plugin_ndisplay.csettings['mediaprofile'].signal_setting_changed.connect( self.on_default_settings_changed)
123 Вызывает self.plugin_ndisplay.csettings['livelink_preset'].signal_setting_changed.connect( self.on_default_settings_changed)
127 Вызывает self.plugin_ndisplay.csettings['custom_exec_commands'].signal_setting_changed.connect( self.on_custom_commands_changed)
131 Вызывает self.refresh_media_profiles()
132 Вызывает self.refresh_livelink_presets()
```

<a id="sym-2113475"></a>

## scan_project_assets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 134 · function

```
scan_project_assets(self)
```

AST · строки 134–136

```
135 Операция — '''Scans project for assets and updates cache, following UAssetSetting pattern'''
136 Вызывает DeviceUnreal.analyze_project_assets()
```

<a id="sym-2113476"></a>

## on_project_assets_updated

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 138 · function

```
on_project_assets_updated(self)
```

AST · строки 138–141

```
139 Операция — '''Called when project assets are updated from any source'''
140 Вызывает self.refresh_media_profiles()
141 Вызывает self.refresh_livelink_presets()
```

<a id="sym-2113477"></a>

## on_config_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 143 · function

```
on_config_changed(self, old_value, new_value)
```

AST · строки 143–153

```
144 Операция — '''Called when nDisplay config file changes - update default selections'''
147 Вызывает self.refresh_media_profiles()
148 Вызывает self.refresh_livelink_presets()
149 Вызывает self.refresh_custom_commands()
152 Вызывает self._set_default_media_profile()
153 Вызывает self._set_default_livelink_preset()
```

<a id="sym-2113478"></a>

## on_default_settings_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 155 · function

```
on_default_settings_changed(self, old_value, new_value)
```

AST · строки 155–159

```
156 Операция — '''Called when default media profile or livelink preset settings change'''
158 Вызывает self._set_default_media_profile()
159 Вызывает self._set_default_livelink_preset()
```

<a id="sym-2113479"></a>

## on_custom_commands_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 161 · function

```
on_custom_commands_changed(self, old_value, new_value)
```

AST · строки 161–163

```
162 Операция — '''Called when custom commands settings change'''
163 Вызывает self.refresh_custom_commands()
```

<a id="sym-2113480"></a>

## _set_default_media_profile

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 165 · function

```
_set_default_media_profile(self)
```

AST · строки 165–175

```
166 Операция — '''Sets the media profile combo box to the default value from nDisplay device settings'''
168 Записывает в default_gamepath значение self.plugin_ndisplay.csettings['mediaprofile'].get_value()
170 Если default_gamepath
172   Цикл — for i in range(self.media_profile_combo.count())
173     Если self.media_profile_combo.itemData(i) == default_gamepath
174       Вызывает self.media_profile_combo.setCurrentIndex(i)
175       Выходит из ближайшего цикла или switch — break
```

<a id="sym-2113481"></a>

## _set_default_livelink_preset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 177 · function

```
_set_default_livelink_preset(self)
```

AST · строки 177–187

```
178 Операция — '''Sets the livelink preset combo box to the default value from nDisplay device settings'''
180 Записывает в default_gamepath значение self.plugin_ndisplay.csettings['livelink_preset'].get_value()
182 Если default_gamepath
184   Цикл — for i in range(self.livelink_preset_combo.count())
185     Если self.livelink_preset_combo.itemData(i) == default_gamepath
186       Вызывает self.livelink_preset_combo.setCurrentIndex(i)
187       Выходит из ближайшего цикла или switch — break
```

<a id="sym-2113482"></a>

## create_media_profile_section

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 189 · function

```
QGroupBox create_media_profile_section(self)
```

AST · строки 189–228

```
190 Операция — '''Creates the Media Profile section of the UI'''
191 Записывает в group_box значение QGroupBox("Media Profile")
192 Записывает в layout значение QVBoxLayout()
195 Записывает в controls_layout значение QHBoxLayout()
198 Записывает в self.media_profile_combo значение sb_widgets.SearchableComboBox(self)
199 Вызывает self.media_profile_combo.setEditable(False)
200 Вызывает self.media_profile_combo.setSizePolicy( QSizePolicy.Expanding, QSizePolicy.Preferred)
202 Вызывает self.media_profile_combo.setMinimumWidth(300)
203 Вызывает self.media_profile_combo.setToolTip( "Select a Media Profile or paste a path from the Content Browser")
205 Вызывает controls_layout.addWidget(self.media_profile_combo)
208 Записывает в self.media_profile_refresh_btn значение QPushButton()
209 Вызывает self.media_profile_refresh_btn.setIcon( QtGui.QIcon(':/icons/images/icon_refresh.png'))
211 Вызывает self.media_profile_refresh_btn.setToolTip("Scan project for Media Profiles")
212 Вызывает self.media_profile_refresh_btn.clicked.connect( self.scan_project_assets)
214 Вызывает self.media_profile_refresh_btn.setMaximumWidth(30)
215 Вызывает controls_layout.addWidget(self.media_profile_refresh_btn)
218 Записывает в self.media_profile_set_btn значение QPushButton("Set")
219 Вызывает self.media_profile_set_btn.setToolTip( "Apply the selected Media Profile to the nDisplay cluster, or clear if (None) is selected")
221 Вызывает self.media_profile_set_btn.clicked.connect( self.on_set_media_profile)
223 Вызывает controls_layout.addWidget(self.media_profile_set_btn)
225 Вызывает layout.addLayout(controls_layout)
226 Вызывает group_box.setLayout(layout)
228 Возвращает group_box
```

<a id="sym-2113483"></a>

## create_livelink_preset_section

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 230 · function

```
QGroupBox create_livelink_preset_section(self)
```

AST · строки 230–269

```
231 Операция — '''Creates the Live Link Preset section of the UI'''
232 Записывает в group_box значение QGroupBox("Live Link Preset")
233 Записывает в layout значение QVBoxLayout()
236 Записывает в controls_layout значение QHBoxLayout()
239 Записывает в self.livelink_preset_combo значение sb_widgets.SearchableComboBox(self)
240 Вызывает self.livelink_preset_combo.setEditable(False)
241 Вызывает self.livelink_preset_combo.setSizePolicy( QSizePolicy.Expanding, QSizePolicy.Preferred)
243 Вызывает self.livelink_preset_combo.setMinimumWidth(300)
244 Вызывает self.livelink_preset_combo.setToolTip( "Select a Live Link Preset or paste a path from the Content Browser")
246 Вызывает controls_layout.addWidget(self.livelink_preset_combo)
249 Записывает в self.livelink_preset_refresh_btn значение QPushButton()
250 Вызывает self.livelink_preset_refresh_btn.setIcon( QtGui.QIcon(':/icons/images/icon_refresh.png'))
252 Вызывает self.livelink_preset_refresh_btn.setToolTip("Scan project for Live Link Presets")
253 Вызывает self.livelink_preset_refresh_btn.clicked.connect( self.scan_project_assets)
255 Вызывает self.livelink_preset_refresh_btn.setMaximumWidth(30)
256 Вызывает controls_layout.addWidget(self.livelink_preset_refresh_btn)
259 Записывает в self.livelink_preset_set_btn значение QPushButton("Set")
260 Вызывает self.livelink_preset_set_btn.setToolTip( "Apply the selected Live Link Preset to the nDisplay cluster, or remove all sources if (None) is selected")
262 Вызывает self.livelink_preset_set_btn.clicked.connect( self.on_set_livelink_preset)
264 Вызывает controls_layout.addWidget(self.livelink_preset_set_btn)
266 Вызывает layout.addLayout(controls_layout)
267 Вызывает group_box.setLayout(layout)
269 Возвращает group_box
```

<a id="sym-2113484"></a>

## create_custom_commands_section

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 271 · function

```
QGroupBox create_custom_commands_section(self)
```

AST · строки 271–313

```
272 Операция — '''Creates the Custom Commands section of the UI'''
274 Записывает в group_box значение QGroupBox("Custom Commands")
275 Записывает в main_layout значение QVBoxLayout()
278 Записывает в self.commands_container значение QWidget()
279 Записывает в self.commands_grid значение QGridLayout(self.commands_container)
280 Вызывает self.commands_grid.setSpacing(5)
283 Цикл — for col in range(self.CUSTOM_COMMANDS_NUM_COLUMNS)
284   Вызывает self.commands_grid.setColumnStretch(col, 1)
286 Вызывает main_layout.addWidget(self.commands_container)
289 Записывает в self.empty_commands_label значение QLabel("No custom commands added yet")
290 Вызывает self.empty_commands_label.setStyleSheet("QLabel { color: gray; }")
291 Вызывает self.empty_commands_label.setAlignment(Qt.AlignCenter)
292 Вызывает main_layout.addWidget(self.empty_commands_label)
295 Записывает в bottom_layout значение QHBoxLayout()
296 Записывает в self.add_command_btn значение QPushButton()
297 Вызывает self.add_command_btn.setIcon( QtGui.QIcon(':/icons/images/PlusSymbol_12x.png'))
299 Вызывает self.add_command_btn.setProperty(u"frameless", True)
300 Вызывает self.add_command_btn.setMaximumWidth(30)
301 Вызывает self.add_command_btn.setToolTip("Add a new custom command")
302 Вызывает self.add_command_btn.clicked.connect(self.add_custom_command)
303 Вызывает bottom_layout.addWidget(self.add_command_btn)
304 Вызывает bottom_layout.addStretch()
306 Вызывает main_layout.addLayout(bottom_layout)
308 Вызывает group_box.setLayout(main_layout)
311 Вызывает self.refresh_custom_commands()
313 Возвращает group_box
```

<a id="sym-2113485"></a>

## refresh_media_profiles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 315 · function

```
refresh_media_profiles(self)
```

AST · строки 315–337

```
316 Операция — '''Refreshes the Media Profile combo box with assets from the cache'''
317 Вызывает self.media_profile_combo.clear()
320 Вызывает self.media_profile_combo.addItem("(None)", "")
323 Записывает в project значение SBCache().query_project(CONFIG.UPROJECT_PATH.get_value())
324 Если project
325   Записывает в assets значение SBCache().query_assets_by_classname( project=project, classnames=DeviceUnreal.MEDIAPROFILE_CLASS_NAMES)
330   Записывает в assets значение sorted(assets, key=lambda x: x.name)
333   Цикл — for asset in assets
334     Вызывает self.media_profile_combo.addItem(asset.name, asset.gamepath)
337 Вызывает self._set_default_media_profile()
```

<a id="sym-2113486"></a>

## refresh_livelink_presets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 339 · function

```
refresh_livelink_presets(self)
```

AST · строки 339–361

```
340 Операция — '''Refreshes the Live Link Preset combo box with assets from the cache'''
341 Вызывает self.livelink_preset_combo.clear()
344 Вызывает self.livelink_preset_combo.addItem("(None)", "")
347 Записывает в project значение SBCache().query_project(CONFIG.UPROJECT_PATH.get_value())
348 Если project
349   Записывает в assets значение SBCache().query_assets_by_classname( project=project, classnames=DeviceUnreal.LIVELINKPRESET_CLASS_NAMES)
354   Записывает в assets значение sorted(assets, key=lambda x: x.name)
357   Цикл — for asset in assets
358     Вызывает self.livelink_preset_combo.addItem(asset.name, asset.gamepath)
361 Вызывает self._set_default_livelink_preset()
```

<a id="sym-2113487"></a>

## on_clipboard_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 363 · function

```
on_clipboard_changed(self)
```

AST · строки 363–375

```
364 Операция — '''Called when clipboard content changes - auto-refresh if relevant assets were pasted'''
365 Записывает в clipboard значение QtWidgets.QApplication.clipboard()
366 Записывает в mime_data значение clipboard.mimeData()
368 Если mime_data.hasText()
369   Записывает в text значение mime_data.text()
372   Если '/Game/' in text or '/Script/' in text
374     Вызывает self.refresh_media_profiles()
375     Вызывает self.refresh_livelink_presets()
```

<a id="sym-2113488"></a>

## on_assets_added_via_clipboard

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 377 · function

```
on_assets_added_via_clipboard(self)
```

AST · строки 377–381

```
378 Операция — '''Called when assets are confirmed to be added via clipboard operations'''
380 Вызывает self.refresh_media_profiles()
381 Вызывает self.refresh_livelink_presets()
```

<a id="sym-2113489"></a>

## get_connected_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 383 · function

```
get_connected_devices(self)
```

AST · строки 383–390

```
384 Операция — '''Returns a list of connected nDisplay devices'''
385 Записывает в devices значение []
386 Если hasattr(self.plugin_ndisplay, 'active_unreal_devices')
387   Цикл — for device in self.plugin_ndisplay.active_unreal_devices
388     Если device.device_type == "nDisplay" and device.is_connected_and_authenticated()
389       Вызывает devices.append(device)
390 Возвращает devices
```

<a id="sym-2113490"></a>

## on_set_media_profile

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 392 · function

```
on_set_media_profile(self)
```

AST · строки 392–425

```
393 Операция — '''Sets the selected Media Profile on the cluster or clears it if (None) is selected'''
394 Записывает в devices значение self.get_connected_devices()
395 Если not devices
396   Вызывает LOGGER.warning("No connected nDisplay devices found")
397   Завершает вызов без значения
400 Записывает в current_index значение self.media_profile_combo.currentIndex()
401 Если current_index > 0
402   Записывает в gamepath значение self.media_profile_combo.currentData()
403   Если gamepath
405     Если not gamepath.endswith('.uasset')
407       Записывает в parts значение gamepath.split('/')
408       Записывает в asset_name значение parts[-1] if parts else ''
409       Записывает в gamepath значение f"{gamepath}.{asset_name}"
411     Записывает в exec_str значение f"MediaProfile.Set {gamepath}"
413     Защищённый блок — try
414       Вызывает devices[0].console_exec_cluster(devices, exec_str)
415       Вызывает LOGGER.info(f"Set Media Profile: {gamepath}")
416       Обработчик исключения — except Exception as e
417         Вызывает LOGGER.error(f"Failed to set Media Profile: {e}")
418 Иначе
420   Записывает в exec_str значение "MediaProfile.Clear"
421   Защищённый блок — try
422     Вызывает devices[0].console_exec_cluster(devices, exec_str)
423     Вызывает LOGGER.info("Cleared Media Profile")
424     Обработчик исключения — except Exception as e
425       Вызывает LOGGER.error(f"Failed to clear Media Profile: {e}")
```

<a id="sym-2113491"></a>

## on_set_livelink_preset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 427 · function

```
on_set_livelink_preset(self)
```

AST · строки 427–456

```
428 Операция — '''Sets the selected Live Link Preset on the cluster or removes all sources if (None) is selected'''
429 Записывает в devices значение self.get_connected_devices()
430 Если not devices
431   Вызывает LOGGER.warning("No connected nDisplay devices found")
432   Завершает вызов без значения
435 Записывает в current_index значение self.livelink_preset_combo.currentIndex()
436 Если current_index > 0
437   Записывает в gamepath значение self.livelink_preset_combo.currentData()
438   Если gamepath
440     Защищённый блок — try: # Create a temporary device instance to use the helper method
442       Записывает в temp_device значение devices[0]
443       Записывает в exec_str значение temp_device.exec_command_for_livelink_preset(gamepath)
445       Вызывает devices[0].console_exec_cluster(devices, exec_str)
446       Вызывает LOGGER.info(f"Set Live Link Preset: {gamepath}")
447       Обработчик исключения — except Exception as e
448         Вызывает LOGGER.error(f"Failed to set Live Link Preset: {e}")
449 Иначе
451   Записывает в exec_str значение "LiveLink.Preset.Clear"
452   Защищённый блок — try
453     Вызывает devices[0].console_exec_cluster(devices, exec_str)
454     Вызывает LOGGER.info("Cleared all Live Link sources")
455     Обработчик исключения — except Exception as e
456       Вызывает LOGGER.error(f"Failed to clear Live Link sources: {e}")
```

<a id="sym-2113492"></a>

## add_custom_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 458 · function

```
add_custom_command(self)
```

AST · строки 458–478

```
459 Операция — '''Shows dialog to add a new custom command'''
461 Записывает в dialog значение CustomCommandDialog(self)
462 Если dialog.exec_() == QDialog.Accepted
463   Записывает в name, command значение dialog.get_values()
466   Записывает в commands значение self._get_custom_commands()
469   Вызывает commands.append({ 'name': name, 'command': command })
475   Вызывает self._save_custom_commands(commands)
478   Вызывает self.refresh_custom_commands()
```

<a id="sym-2113493"></a>

## edit_custom_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 480 · function

```
edit_custom_command(self, index)
```

AST · строки 480–492

```
481 Операция — '''Shows dialog to edit an existing custom command'''
483 Записывает в commands значение self._get_custom_commands()
485 Если 0 <= index < len(commands)
486   Записывает в cmd значение commands[index]
487   Записывает в dialog значение CustomCommandDialog(self, cmd['name'], cmd['command'])
488   Если dialog.exec_() == QDialog.Accepted
489     Записывает в name, command значение dialog.get_values()
490     Записывает в commands[index] значение {'name': name, 'command': command}
491     Вызывает self._save_custom_commands(commands)
492     Вызывает self.refresh_custom_commands()
```

<a id="sym-2113494"></a>

## remove_custom_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 494 · function

```
remove_custom_command(self, index)
```

AST · строки 494–511

```
495 Операция — '''Removes a custom command after confirmation'''
497 Записывает в commands значение self._get_custom_commands()
499 Если 0 <= index < len(commands)
500   Записывает в cmd значение commands[index]
501   Записывает в reply значение QMessageBox.question( self, 'Remove Custom Command', f"Remove command '{cmd['name']}'?", QMessageBox.Yes | QMessageBox.No, QMessageBox.No )
508   Если reply == QMessageBox.Yes
509     Вызывает commands.pop(index)
510     Вызывает self._save_custom_commands(commands)
511     Вызывает self.refresh_custom_commands()
```

<a id="sym-2113495"></a>

## move_custom_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 513 · function

```
move_custom_command(self, from_index, to_index)
```

AST · строки 513–528

```
514 Операция — '''Moves a custom command from one position to another'''
516 Записывает в commands значение self._get_custom_commands()
518 Если (0 <= from_index < len(commands) and 0 <= to_index < len(commands) and from_index != to_index)
523   Записывает в command значение commands.pop(from_index)
524   Вызывает commands.insert(to_index, command)
527   Вызывает self._save_custom_commands(commands)
528   Вызывает self.refresh_custom_commands()
```

<a id="sym-2113496"></a>

## execute_custom_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 530 · function

```
execute_custom_command(self, command)
```

AST · строки 530–543

```
531 Операция — '''Executes a custom command on the nDisplay cluster'''
533 Записывает в devices значение self.get_connected_devices()
535 Если not devices
536   Вызывает LOGGER.warning("No connected nDisplay devices found")
537   Завершает вызов без значения
539 Защищённый блок — try
540   Вызывает devices[0].console_exec_cluster(devices, command)
541   Вызывает LOGGER.info(f"Executed custom command: {command}")
542   Обработчик исключения — except Exception as e
543     Вызывает LOGGER.error(f"Failed to execute custom command: {e}")
```

<a id="sym-2113497"></a>

## refresh_custom_commands

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 545 · function

```
refresh_custom_commands(self)
```

AST · строки 545–605

```
546 Операция — '''Refreshes the custom command buttons from settings'''
549 Цикл с условием — while self.commands_grid.count()
550   Записывает в item значение self.commands_grid.takeAt(0)
551   Если item.widget()
552     Вызывает item.widget().deleteLater()
555 Записывает в commands значение self._get_custom_commands()
558 Вызывает self.empty_commands_label.setVisible(len(commands) == 0)
559 Вызывает self.commands_container.setVisible(len(commands) > 0)
562 Записывает в columns значение self.CUSTOM_COMMANDS_NUM_COLUMNS
563 Цикл — for i, cmd in enumerate(commands)
564   Записывает в row значение i // columns
565   Записывает в col значение i % columns
568   Записывает в button_widget значение QWidget()
569   Вызывает button_widget.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Fixed)
570   Записывает в button_layout значение QHBoxLayout(button_widget)
571   Вызывает button_layout.setContentsMargins(0, 0, 0, 0)
572   Вызывает button_layout.setSpacing(2)
575   Записывает в cmd_btn значение QPushButton()
576   Вызывает cmd_btn.setMinimumHeight(50)
577   Вызывает cmd_btn.setToolTip(f"Execute: {cmd['command']}")
578   Вызывает cmd_btn.setSizePolicy(QSizePolicy.Expanding, QSizePolicy.Fixed)
579   Вызывает cmd_btn.clicked.connect(lambda checked=False, c=cmd['command']: self.execute_custom_command(c))
582   Записывает в btn_label значение QLabel(cmd['name'])
583   Вызывает btn_label.setWordWrap(True)
584   Вызывает btn_label.setAlignment(Qt.AlignCenter)
585   Вызывает btn_label.setStyleSheet("QLabel { background: transparent; }")
588   Записывает в btn_layout значение QVBoxLayout(cmd_btn)
589   Вызывает btn_layout.setContentsMargins(5, 5, 5, 5)
590   Вызывает btn_layout.addWidget(btn_label)
592   Вызывает button_layout.addWidget(cmd_btn)
595   Записывает в options_btn значение QToolButton()
596   Вызывает options_btn.setIcon(QtGui.QIcon(':/icons/images/down_arrow.png'))
597   Вызывает options_btn.setProperty(u"frameless", True)
598   Вызывает options_btn.setFixedWidth(30)
599   Вызывает options_btn.setSizePolicy(QSizePolicy.Fixed, QSizePolicy.Fixed)
600   Вызывает options_btn.setToolTip("Edit or remove this command")
601   Вызывает options_btn.clicked.connect(lambda checked=False, idx=i, btn=options_btn: self._show_command_menu(idx, btn))
603   Вызывает button_layout.addWidget(options_btn, 0, Qt.AlignTop)
605   Вызывает self.commands_grid.addWidget(button_widget, row, col)
```

<a id="sym-2113498"></a>

## _show_command_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 607 · function

```
_show_command_menu(self, index, button)
```

AST · строки 607–633

```
608 Операция — '''Shows context menu for command editing/removal'''
610 Записывает в menu значение QtWidgets.QMenu(self)
611 Записывает в commands значение self._get_custom_commands()
613 Записывает в edit_action значение menu.addAction(QtGui.QIcon(':/icons/images/icon_edit.png'), "Edit")
614 Вызывает edit_action.triggered.connect(lambda: self.edit_custom_command(index))
616 Вызывает menu.addSeparator()
619 Записывает в move_back_action значение menu.addAction("Move Back")
620 Вызывает move_back_action.setEnabled(index > 0)
621 Вызывает move_back_action.triggered.connect(lambda: self.move_custom_command(index, index - 1))
624 Записывает в move_forward_action значение menu.addAction("Move Forward")
625 Вызывает move_forward_action.setEnabled(index < len(commands) - 1)
626 Вызывает move_forward_action.triggered.connect(lambda: self.move_custom_command(index, index + 1))
628 Вызывает menu.addSeparator()
630 Записывает в remove_action значение menu.addAction(QtGui.QIcon(':/icons/images/icon_remove.png'), "Remove")
631 Вызывает remove_action.triggered.connect(lambda: self.remove_custom_command(index))
633 Вызывает menu.exec_(button.mapToGlobal(button.rect().bottomLeft()))
```

<a id="sym-2113499"></a>

## _get_custom_commands

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 635 · function

```
_get_custom_commands(self)
```

AST · строки 635–645

```
636 Операция — '''Gets custom commands from settings'''
638 Записывает в commands_json значение self.plugin_ndisplay.csettings['custom_exec_commands'].get_value()
639 Записывает в commands значение []
640 Цикл — for cmd_str in commands_json
641   Защищённый блок — try
642     Вызывает commands.append(json.loads(cmd_str))
643     Обработчик исключения — except json.JSONDecodeError
644       Вызывает LOGGER.warning(f"Invalid custom command JSON: {cmd_str}")
645 Возвращает commands
```

<a id="sym-2113500"></a>

## _save_custom_commands

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/ndisplay_tools_ui.py, строка 647 · function

```
_save_custom_commands(self, commands)
```

AST · строки 647–651

```
648 Операция — '''Saves custom commands to settings'''
650 Записывает в commands_json значение [json.dumps(cmd) for cmd in commands]
651 Вызывает self.plugin_ndisplay.csettings['custom_exec_commands'].update_value(commands_json)
```

<a id="sym-2113501"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 59 · function

```
__init__(self, existing_devices, parent=None)
```

AST · строки 59–156

```
60 Вызывает super().__init__( device_type="nDisplay", existing_devices=existing_devices, parent=parent)
65 Вызывает self.setMinimumWidth(640)
68 Вызывает self.form_layout.removeRow(self.name_field)
69 Вызывает self.form_layout.removeRow(self.address_field)
70 Записывает в self.name_field значение None
71 Записывает в self.address_field значение None
74 Записывает в grid_layout значение QtWidgets.QGridLayout()
78 Записывает в lblConfigFile значение QtWidgets.QLabel(self, text="Config File")
81 Записывает в self.cbConfigs значение sb_widgets.SearchableComboBox(self)
82 Вызывает self.cbConfigs.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Preferred)
83 Вызывает self.cbConfigs.setEditable(True)
86 Записывает в self.btnBrowse значение QtWidgets.QPushButton(self, text="Browse")
87 Вызывает self.btnBrowse.clicked.connect(self.on_clicked_btnBrowse)
90 Записывает в self.btnFindConfigs значение QtWidgets.QPushButton(self, text="Populate")
91 Вызывает self.btnFindConfigs.clicked.connect(self.on_clicked_btnFindConfigs)
93 Записывает в config_file_layout значение QtWidgets.QHBoxLayout()
94 Вызывает config_file_layout.addWidget(self.cbConfigs)
95 Вызывает config_file_layout.addWidget(self.btnBrowse)
96 Вызывает config_file_layout.addWidget(self.btnFindConfigs)
98 Вызывает grid_layout.addWidget(lblConfigFile, 0, 0)
99 Вызывает grid_layout.addLayout(config_file_layout, 0, 1)
103 Записывает в lblLaunchAs значение QtWidgets.QLabel(self, text="Launch As")
104 Записывает в self.cmbLaunchAs значение QtWidgets.QComboBox(self)
105 Вызывает self.cmbLaunchAs.addItems([LaunchMode.Standalone.value, LaunchMode.Packaged.value])
106 Вызывает self.cmbLaunchAs.currentIndexChanged.connect(self.on_cmbLaunchAs_currentIndexChanged)
108 Записывает в launch_as_layout значение QtWidgets.QHBoxLayout()
109 Вызывает launch_as_layout.addWidget(self.cmbLaunchAs)
110 Вызывает launch_as_layout.setAlignment(QtCore.Qt.AlignLeft)
112 Вызывает grid_layout.addWidget(lblLaunchAs, 1, 0)
113 Вызывает grid_layout.addLayout(launch_as_layout, 1, 1)
116 Записывает в self.lblPath значение QtWidgets.QLabel(self, text=DevicenDisplay.csettings['packaged_game_path'].nice_name)
117 Вызывает self.lblPath.setEnabled(False)
118 Записывает в self.pathField значение QtWidgets.QLineEdit(self)
119 Вызывает self.pathField.setEnabled(False)
120 Записывает в self.btnPathBrowse значение QtWidgets.QPushButton(self, text="...")
121 Вызывает self.btnPathBrowse.setEnabled(False)
122 Вызывает self.btnPathBrowse.clicked.connect(self.on_clicked_btnPathBrowse)
124 Записывает в path_layout значение QtWidgets.QHBoxLayout()
125 Вызывает path_layout.addWidget(self.pathField)
126 Вызывает path_layout.addWidget(self.btnPathBrowse)
128 Вызывает grid_layout.addWidget(self.lblPath, 2, 0)
129 Вызывает grid_layout.addLayout(path_layout, 2, 1)
132 Вызывает self.form_layout.addRow(grid_layout)
135 Записывает в spacer_layout значение QtWidgets.QHBoxLayout()
136 Вызывает spacer_layout.addItem( QtWidgets.QSpacerItem( 20, 20, QtWidgets.QSizePolicy.Minimum, QtWidgets.QSizePolicy.Expanding))
140 Вызывает self.form_layout.addRow("", spacer_layout)
143 Записывает в self.existing_ndisplay_devices значение []
145 Цикл — for device in existing_devices
146   Если device.device_type == "nDisplay" or str(device.device_type).startswith("nDisplay")
147     Вызывает self.existing_ndisplay_devices.append(device)
149 Если self.existing_ndisplay_devices
150   Вызывает self.layout().addWidget( QtWidgets.QLabel( "Warning! All existing nDisplay devices will be " "replaced."))
156 Вызывает self.recall_config_itemDatas()
```

<a id="sym-2113502"></a>

## refresh_validity

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 159 · function

```
refresh_validity(self)
```

AST · строки 159–161

```
161 Операция — pass
```

<a id="sym-2113503"></a>

## on_cmbLaunchAs_currentIndexChanged

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 163 · function

```
on_cmbLaunchAs_currentIndexChanged(self, state)
```

AST · строки 163–172

```
164 Операция — ''' Called when the user changes the state of the LaunchAs dropdown
    It updates the editability of the packaged game path selection accordingly.
    '''
167 Записывает в is_packaged значение self.is_packaged_game()
169 Вызывает self.lblPath.setEnabled(is_packaged)
170 Вызывает self.pathField.setEnabled(is_packaged)
171 Вызывает self.pathField.setEnabled(is_packaged)
172 Вызывает self.btnPathBrowse.setEnabled(is_packaged)
```

<a id="sym-2113504"></a>

## on_clicked_btnPathBrowse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 174 · function

```
on_clicked_btnPathBrowse(self)
```

AST · строки 174–186

```
175 Операция — ''' Called to browse for the packaged game executable path.'''
177 Записывает в file_dialog значение QtWidgets.QFileDialog(self)
178 Записывает в file_path, _ значение file_dialog.getOpenFileName( self, "Select Executable", "", "All Files (*);;Executables (*.exe);;Scripts (*.bat *.cmd *.sh)" )
185 Если file_path
186   Вызывает self.pathField.setText(os.path.normpath(file_path))
```

<a id="sym-2113505"></a>

## recall_config_itemDatas

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 188 · function

```
recall_config_itemDatas(self)
```

AST · строки 188–212

```
189 Операция — '''
    Populate the config combobox with the already found configs, avoiding
    having to re-find every time.
    '''
195 Записывает в cur_item значение self.cbConfigs.currentData()
197 Вызывает self.cbConfigs.clear()
199 Записывает в project значение SBCache().query_project(CONFIG.UPROJECT_PATH.get_value())
200 Если project is None
201   Завершает вызов без значения
203 Записывает в assets значение SBCache().query_assets_by_classname(project=project, classnames=DeviceUnreal.NDISPLAY_CLASS_NAMES)
205 Цикл — for asset in assets
206   Вызывает self.cbConfigs.addItem(asset.name, asset)
209 Цикл — for item_idx in range(self.cbConfigs.count())
210   Если cur_item and (cur_item.name == self.cbConfigs.itemData(item_idx).name)
211     Вызывает self.cbConfigs.setCurrentIndex(item_idx)
212     Выходит из ближайшего цикла или switch — break
```

<a id="sym-2113506"></a>

## current_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 214 · function

```
current_config_path(self)
```

AST · строки 214–230

```
215 Операция — ''' Get currently selected config path in the combobox '''
219 Записывает в itemText значение self.cbConfigs.currentText()
220 Обновляет asset операцией : Asset = с self.cbConfigs.currentData()
222 Если (self.cbConfigs.currentData() is None or asset.name != itemText)
224   Записывает в config_path значение itemText.replace('"', '').strip()
225 Иначе
226   Записывает в config_path значение asset.localpath.replace('"', '').strip()
229 Записывает в config_path значение os.path.normpath(config_path)
230 Возвращает config_path
```

<a id="sym-2113507"></a>

## is_packaged_game

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 232 · function

```
is_packaged_game(self)
```

AST · строки 232–234

```
233 Операция — ''' Returns true if this is a packaged game'''
234 Возвращает self.cmbLaunchAs.currentText() == LaunchMode.Packaged.value
```

<a id="sym-2113508"></a>

## packaged_game_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 236 · function

```
packaged_game_path(self)
```

AST · строки 236–238

```
237 Операция — ''' Returns the path to the packaged game'''
238 Возвращает self.pathField.text()
```

<a id="sym-2113509"></a>

## result

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 240 · function

```
result(self)
```

AST · строки 240–249

```
241 Записывает в res значение super().result()
242 Если res == QtWidgets.QDialog.Accepted
243   Записывает в config_path значение self.current_config_path()
244   Вызывает DevicenDisplay.csettings['ndisplay_config_file'].update_value(config_path)
245   Записывает в launch_mode значение LaunchMode.Packaged.value if self.is_packaged_game() else LaunchMode.Standalone.value
246   Вызывает DevicenDisplay.csettings['launch_mode'].update_value(launch_mode)
247   Вызывает DevicenDisplay.csettings['packaged_game_path'].update_value(self.packaged_game_path())
249 Возвращает res
```

<a id="sym-2113510"></a>

## on_clicked_btnBrowse

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 251 · function

```
on_clicked_btnBrowse(self)
```

AST · строки 251–280

```
252 Операция — ''' Opens a file dialog to browse for the config file
    '''
255 Записывает в start_path значение ''
258 Записывает в last_config_path значение DevicenDisplay.csettings['ndisplay_config_file'].get_value()
260 Если os.path.exists(last_config_path)
261   Записывает в start_path значение os.path.split(last_config_path)[0]
264 Если not start_path
265   Записывает в content_path значение os.path.join(os.path.split(CONFIG.UPROJECT_PATH.get_value())[0],'Content')
266   Если os.path.exists(content_path)
267     Записывает в start_path значение content_path
270 Если not start_path
271   Записывает в start_path значение str(Path.home())
274 Записывает в cfg_path, _ значение QtWidgets.QFileDialog.getOpenFileName( self, "Select nDisplay config file", start_path, "nDisplay Config (*.ndisplay *.uasset)")
279 Если len(cfg_path) > 0 and os.path.exists(cfg_path)
280   Вызывает self.cbConfigs.setCurrentText(cfg_path)
```

<a id="sym-2113511"></a>

## on_clicked_btnFindConfigs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 282 · function

```
on_clicked_btnFindConfigs(self)
```

AST · строки 282–288

```
283 Операция — ''' Finds and populates config combobox '''
285 Вызывает DeviceUnreal.analyze_project_assets()
288 Вызывает self.recall_config_itemDatas()
```

<a id="sym-2113512"></a>

## devices_to_add

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 290 · function

```
devices_to_add(self)
```

AST · строки 290–311

```
291 Записывает в cfg_file значение self.current_config_path()
292 Защищённый блок — try
293   Записывает в devices значение DevicenDisplay.parse_config(cfg_file).nodes
295   Если len(devices) == 0
296     Вызывает LOGGER.error( "Could not read any devices from nDisplay config file " f"{cfg_file}")
302   Цикл — for node in devices
303     Если node['primary']
304       Вызывает DevicenDisplay.csettings['primary_device_name'].update_value(node['name'])
305       Выходит из ближайшего цикла или switch — break
307   Возвращает devices
309   Обработчик исключения — except (IndexError, KeyError, FileNotFoundError)
310     Вызывает LOGGER.error(f"Error parsing nDisplay config file {cfg_file}")
311     Возвращает []
```

<a id="sym-2113513"></a>

## devices_to_remove

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 313 · function

```
devices_to_remove(self)
```

AST · строки 313–314

```
314 Возвращает self.existing_ndisplay_devices
```

<a id="sym-2113514"></a>

## on_name_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 321 · function

```
on_name_changed(self, text)
```

AST · строки 321–330

```
322 Вызывает super().on_name_changed(text)
324 Если self.name_line_edit.is_valid
325   Записывает в parent значение self.name_line_edit.parent()
326   Если parent
327     Записывает в point значение parent.mapToGlobal(self.name_line_edit.geometry().topRight())
328     Вызывает self.help_tool_tip.showText( point, "WARNING: Device names must match the nDisplay configuration")
```

<a id="sym-2113515"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 332 · function

```
_add_control_buttons(self)
```

AST · строки 332–334

```
333 Записывает в self._autojoin_visible значение False
334 Вызывает super()._add_control_buttons()
```

<a id="sym-2113516"></a>

## add_widget_to_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 336 · function

```
add_widget_to_layout(self, widget)
```

AST · строки 336–354

```
337 Операция — ''' DeviceWidget base class method override. '''
339 Если widget == self.name_line_edit
340   Вызывает self.add_primary_button()
343   Записывает в btn_added_width значение ( max( self.primary_button.iconSize().width(), self.primary_button.minimumSize().width()) + 2 * self.layout.spacing() + self.primary_button.contentsMargins().left() + self.primary_button.contentsMargins().right())
351   Записывает в le_maxwidth значение self.name_line_edit.maximumWidth() - btn_added_width
352   Вызывает self.name_line_edit.setMaximumWidth(le_maxwidth)
354 Вызывает super().add_widget_to_layout(widget)
```

<a id="sym-2113517"></a>

## add_primary_button

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 356 · function

```
add_primary_button(self)
```

AST · строки 356–375

```
357 Операция — '''
    Adds to the layout a button to select which device should be the
    primary device in the cluster.
    '''
362 Записывает в self.primary_button значение sb_widgets.ControlQPushButton.create( ':/icons/images/star_yellow_off.png', icon_disabled=':/icons/images/star_yellow_off.png', icon_hover=':/icons/images/star_yellow_off.png', icon_disabled_on=':/icons/images/star_yellow_off.png', icon_on=':/icons/images/star_yellow.png', icon_hover_on=':/icons/images/star_yellow.png', icon_size=QtCore.QSize(16, 16), tool_tip='Select as primary node' )
373 Вызывает self.add_widget_to_layout(self.primary_button)
375 Вызывает self.primary_button.clicked.connect(self.on_primary_button_clicked)
```

<a id="sym-2113518"></a>

## on_primary_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 377 · function

```
on_primary_button_clicked(self)
```

AST · строки 377–380

```
378 Операция — ''' Called when primary_button is clicked '''
380 Вызывает self.signal_device_widget_primary.emit(self)
```

<a id="sym-2113519"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 386 · function

```
__init__(self)
```

AST · строки 386–388

```
387 Записывает в self.nodes значение []
388 Записывает в self.uasset_path значение ''
```

<a id="sym-2113520"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 735 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 735–830

```
736 Вызывает super().__init__(name, address, **kwargs)
738 Записывает в self.settings значение { 'ue_command_line': StringSetting( attr_name="ue_command_line", nice_name="UE Command Line", value=kwargs.get("ue_command_line", ''), allow_reset=False, is_read_only=True, category="Command Line Args", ), 'window_position': Setting( attr_name="window_position", nice_name="Window Position", value=tuple(kwargs.get("window_position", (0, 0))), show_ui=False ), 'window_resolution': Setting( attr_name="window_resolution", nice_name="Window Resolution", value=tuple(kwargs.get("window_resolution", (100, 100))), show_ui=False ), 'fullscreen': BoolSetting( attr_name="fullscreen", nice_name="fullscreen", value=kwargs.get("fullscreen", False), show_ui=False ), 'headless' : BoolSetting( attr_name="headless", nice_name="headless", value=kwargs.get("renderHeadless", False), show_ui=False ), 'config_graphics_adapter' : IntSetting( attr_name="config_graphics_adapter", nice_name="Config Graphics Adapter", value=kwargs.get("graphics_adapter", -1), show_ui=False ), }
779 Записывает в self.render_mode_cmdline_opts значение { "Mono": "-dc_dev_mono", "Frame sequential": "-quad_buffer_stereo", "Side-by-Side": "-dc_dev_side_by_side", "Top-bottom": "-dc_dev_top_bottom" }
786 Записывает в self.pending_transfer_cfg значение False
787 Записывает в self.pending_transfer_uasset значение False
788 Обновляет self.bp_object_path операцией : Optional[str] = с None
789 Записывает в self.path_to_config_on_host значение DevicenDisplay.csettings[ 'ndisplay_config_file'].get_value()
792 Вызывает CONFIG.ENGINE_DIR.signal_setting_overridden.connect( self.on_cmdline_affecting_override)
794 Вызывает CONFIG.ENGINE_DIR.signal_setting_changed.connect( self.on_change_setting_affecting_command_line)
796 Вызывает CONFIG.UPROJECT_PATH.signal_setting_overridden.connect( self.on_cmdline_affecting_override)
798 Вызывает CONFIG.UPROJECT_PATH.signal_setting_changed.connect( self.on_change_setting_affecting_command_line)
802 Цикл — for csetting in self.__class__.plugin_settings()
803   Вызывает csetting.signal_setting_changed.connect( self.on_change_setting_affecting_command_line)
806 Записывает в self.unreal_client.delegates[ 'send file complete'] значение self.on_send_file_complete
808 Записывает в self.unreal_client.delegates[ 'get sync status'] значение self.on_get_sync_status
810 Записывает в self.unreal_client.delegates[ 'refresh mosaics'] значение self.on_refresh_mosaics
814 Вызывает self.__class__.create_monitor_if_necessary()
817 Записывает в self.nodeconfig значение {}
819 Если len(self.settings['ue_command_line'].get_value()) == 0
820   Вызывает self.generate_unreal_command_line()
822 Защищённый блок — try
823   Записывает в cfg_file значение DevicenDisplay.csettings[ 'ndisplay_config_file'].get_value(self.name)
825   Вызывает self.update_settings_controlled_by_config(cfg_file)
826   Обработчик исключения — except Exception
827     Вызывает LOGGER.error( f"{self.name}: Could not update from '{cfg_file}' during " "initialization. \n\n=== Traceback BEGIN ===\n" f"{traceback.format_exc()}=== Traceback END ===\n")
```

<a id="sym-2113521"></a>

## create_monitor_if_necessary

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 833 · function

```
create_monitor_if_necessary(cls)
```

AST · строки 833–839

```
834 Операция — ''' Creates the nDisplay Monitor if it doesn't exist yet. '''
836 Если not DevicenDisplay.ndisplay_monitor
837   Записывает в DevicenDisplay.ndisplay_monitor значение nDisplayMonitor(None)
839 Возвращает DevicenDisplay.ndisplay_monitor
```

<a id="sym-2113522"></a>

## on_change_setting_affecting_command_line

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 841 · function

```
on_change_setting_affecting_command_line(self, oldval, newval)
```

AST · строки 841–842

```
842 Вызывает self.generate_unreal_command_line()
```

<a id="sym-2113523"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 845 · function

```
plugin_settings(cls)
```

AST · строки 845–852

```
846 Операция — ''' Returns common settings that belong to all devices of this class.
    '''
848 Возвращает list(cls.csettings.values()) + [ DeviceUnreal.csettings['port'], DeviceUnreal.csettings['roles_filename'], DeviceUnreal.csettings['stage_session_id'], ]
```

<a id="sym-2113524"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 854 · function

```
device_settings(self)
```

AST · строки 854–860

```
855 Операция — '''
    This is given to the config, so that it knows to save them when they
    change. settings_dialog.py will try to create a UI for each setting if
    setting.show_ui is True.
    '''
860 Возвращает super().device_settings() + list(self.settings.values())
```

<a id="sym-2113525"></a>

## setting_overrides

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 862 · function

```
setting_overrides(self)
```

AST · строки 862–880

```
863 Возвращает [ DevicenDisplay.csettings['ndisplay_cmd_args'], DevicenDisplay.csettings['ndisplay_exec_cmds'], DevicenDisplay.csettings['ndisplay_dp_cvars'], DevicenDisplay.csettings['max_gpu_count'], DevicenDisplay.csettings['priority_modifier'], DevicenDisplay.csettings['udpmessaging_unicast_endpoint'], DevicenDisplay.csettings['udpmessaging_extra_static_endpoints'], DevicenDisplay.csettings['livelink_preset'], DevicenDisplay.csettings['mediaprofile'], DevicenDisplay.csettings['graphics_adapter'], DevicenDisplay.csettings['packaged_game_path'], DevicenDisplay.csettings['render_mode'], CONFIG.ENGINE_DIR, CONFIG.SOURCE_CONTROL_WORKSPACE, CONFIG.PROJECT_WORKSPACE, CONFIG.UPROJECT_PATH, ]
```

<a id="sym-2113526"></a>

## on_cmdline_affecting_override

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 882 · function

```
on_cmdline_affecting_override(self, device_name)
```

AST · строки 882–884

```
883 Если self.name == device_name
884   Вызывает self.generate_unreal_command_line()
```

<a id="sym-2113527"></a>

## is_recording_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 887 · function

```
is_recording_device(self)
```

AST · строки 887–888

```
888 Возвращает False
```

<a id="sym-2113528"></a>

## executable_filename

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 893 · function

```
executable_filename(self)
```

AST · строки 893–894

```
894 Возвращает DevicenDisplay.csettings["executable_filename"].get_value()
```

<a id="sym-2113529"></a>

## extra_cmdline_args_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 897 · function

```
str extra_cmdline_args_setting(self)
```

AST · строки 897–899

```
898 Возвращает DevicenDisplay.csettings['ndisplay_cmd_args'].get_value( self.name)
```

<a id="sym-2113530"></a>

## udpmessaging_unicast_endpoint_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 902 · function

```
str udpmessaging_unicast_endpoint_setting(self)
```

AST · строки 902–904

```
903 Возвращает DevicenDisplay.csettings[ 'udpmessaging_unicast_endpoint'].get_value(self.name)
```

<a id="sym-2113531"></a>

## udpmessaging_extra_static_endpoints_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 907 · function

```
str udpmessaging_extra_static_endpoints_setting(self)
```

AST · строки 907–909

```
908 Возвращает DevicenDisplay.csettings[ 'udpmessaging_extra_static_endpoints'].get_value(self.name)
```

<a id="sym-2113532"></a>

## generate_multiplayer_map_name_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 911 · function

```
generate_multiplayer_map_name_args(self, map_name)
```

AST · строки 911–974

```
913 Записывает в primary_device значение self.get_primary_node_device()
914 Записывает в primary_device_name значение 'Node_0' if primary_device is None else primary_device.name
915 Записывает в primary_device_address значение '127.0.0.1' if primary_device is None else primary_device.address
917 Записывает в primary_node_binary_event_port значение 41004
920 Если self.nodeconfig and 'port_ce_binary' in self.nodeconfig
921   Записывает в primary_node_binary_event_port значение self.nodeconfig['port_ce_binary']
923 Записывает в cluster_nodes_count значение 0
924 Цикл — for device in self.active_unreal_devices
925   Записывает в is_device_connected значение (device.status == DeviceStatus.CLOSED) or (device.status == DeviceStatus.OPEN)
926   Если (device.device_type == "nDisplay") and is_device_connected
927     Записывает в cluster_nodes_count значение cluster_nodes_count + 1
929 Вложенное определение — def get_common_args():
940 Вложенное определение — def get_client_args(server_address):
947 Записывает в multiplayer_mode_name значение DevicenDisplay.csettings["multiplayer_mode"].get_value()
950 Если multiplayer_mode_name == 'None'
951   Возвращает map_name
953 Вложенное определение — def is_local_address(address):
957 Если multiplayer_mode_name == 'Dedicated server'
958   Записывает в dedicated_server_address значение DevicenDisplay.csettings["dedicated_server_address"].get_value()
960   Возвращает get_client_args( f'{dedicated_server_address}:{DevicenDisplay.csettings["dedicated_server_port"].get_value()}')
964 Если not self.is_primary()
965   Возвращает get_client_args(primary_device_address)
967 Если map_name_is_valid(map_name)
968   Возвращает '?'.join([map_name, 'Listen', get_common_args()])
970 Записывает в current_map_name значение get_game_launch_level_path()
971 Если current_map_name.strip() == ''
972   Возвращает map_name
974 Возвращает '?'.join([current_map_name, 'Listen', get_common_args()])
```

<a id="sym-2113533"></a>

## generate_multiplayer_map_name_args::get_common_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 929 · function

```
generate_multiplayer_map_name_args::get_common_args()
```

AST · строки 929–938

```
930 Операция — """ 
    get common args for client and server 
    """
933 Возвращает '?'.join([ f'ClusterId={os.getpid()}', f'PrimaryNodeId={primary_device_name}', f'PrimaryNodePort={primary_node_binary_event_port}', f'ClusterNodesCount={cluster_nodes_count}' ])
```

<a id="sym-2113534"></a>

## generate_multiplayer_map_name_args::get_client_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 940 · function

```
generate_multiplayer_map_name_args::get_client_args(server_address)
```

AST · строки 940–945

```
941 Возвращает '?'.join([ server_address, f'node={self.name}', get_common_args() ])
```

<a id="sym-2113535"></a>

## generate_multiplayer_map_name_args::is_local_address

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 953 · function

```
generate_multiplayer_map_name_args::is_local_address(address)
```

AST · строки 953–954

```
954 Возвращает address == SETTINGS.ADDRESS.get_value() or address == '127.0.0.1'
```

<a id="sym-2113536"></a>

## should_use_project_path_in_command_line

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 976 · function

```
bool should_use_project_path_in_command_line(self)
```

AST · строки 976–992

```
977 Операция — ''' Returns true if the project path should be added to the command line.
    This is normally true when launching the editor, but not when launching a cooked game executable.
    '''
982 Если self.is_packaged_game()
983   Возвращает False
986 Записывает в default_exe значение Path(DeviceUnreal.csettings['ue_exe']._original_value)
989 Записывает в exe значение Path(self.generate_exe_path())
992 Возвращает exe.stem.lower().startswith(default_exe.stem.lower())
```

<a id="sym-2113537"></a>

## is_packaged_game

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 994 · function

```
bool is_packaged_game(self)
```

AST · строки 994–996

```
995 Операция — ''' Returns True if this node is launching as a package game'''
996 Возвращает DevicenDisplay.csettings['launch_mode'].get_value() == LaunchMode.Packaged.value
```

<a id="sym-2113538"></a>

## get_packaged_game_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 998 · function

```
str get_packaged_game_path(self)
```

AST · строки 998–1000

```
999 Операция — ''' Returns the packaged game executable path '''
1000 Возвращает DevicenDisplay.csettings['packaged_game_path'].get_value(self.name)
```

<a id="sym-2113539"></a>

## get_remote_log_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1002 · function

```
get_remote_log_path(self)
```

AST · строки 1002–1011

```
1003 Операция — ''' Override from base class '''
1007 Если self.is_packaged_game()
1008   Записывает в exe_path значение Path(self.get_packaged_game_path())
1009   Возвращает exe_path.with_name(exe_path.stem) / 'Saved' / 'Logs'
1011 Возвращает super().get_remote_log_path()
```

<a id="sym-2113540"></a>

## generate_exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1013 · function

```
str generate_exe_path(self)
```

AST · строки 1013–1021

```
1014 Операция — ''' Uses the packaged executable path when this is a packaged game launch
    Note: We didn't override generate_unreal_exe_path because Fill DDCs would grab the wrong executable. '''
1018 Если self.is_packaged_game()
1019   Возвращает self.get_packaged_game_path()
1021 Возвращает super().generate_unreal_exe_path()
```

<a id="sym-2113541"></a>

## generate_unreal_command_line

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1023 · function

```
generate_unreal_command_line(self, map_name="")
```

AST · строки 1023–1384

```
1025 Записывает в uproject значение ''
1027 Если self.should_use_project_path_in_command_line()
1028   Записывает в uproject значение CONFIG.UPROJECT_PATH.get_value(self.name)
1031 Если uproject != ""
1036   Если self._remote_path_uses_windows_separators()
1037     Записывает в uproject значение os.path.normpath(uproject)
1038   Записывает в uproject значение f'"{uproject}"'
1041 Записывает в additional_args значение self.extra_cmdline_args_setting
1044 Записывает в cfg_file значение self.path_to_config_on_host
1047 Записывает в win_pos значение self.settings['window_position'].get_value()
1048 Записывает в win_res значение self.settings['window_resolution'].get_value()
1049 Записывает в fullscreen значение self.settings['fullscreen'].get_value()
1050 Записывает в headless значение self.settings['headless'].get_value()
1053 Записывает в render_mode значение self.render_mode_cmdline_opts[ DevicenDisplay.csettings['render_mode'].get_value(self.name)]
1055 Записывает в render_api значение DevicenDisplay.csettings['render_api'].get_value( self.name)
1057 Записывает в render_api значение f"-{render_api}"
1058 Записывает в use_all_cores значение ( "-useallavailablecores" if DevicenDisplay.csettings['use_all_available_cores'].get_value( self.name) else "")
1063 Записывает в no_texture_streaming значение ( "-notexturestreaming" if not DevicenDisplay.csettings['texture_streaming'].get_value( self.name) else "")
1070 Записывает в no_sound значение ( "-nosound" if not DevicenDisplay.csettings['sound'].get_value(self.name) else "")
1076 Записывает в no_mcp значение ( "-nomcp" if not DevicenDisplay.csettings['mcp'].get_value(self.name) else "")
1082 Записывает в no_loading_screen значение ( "-NoLoadingScreen" if not DevicenDisplay.csettings['loading_screen'].get_value(self.name) else "")
1088 Записывает в no_python значение ( "-DisablePython" if not DevicenDisplay.csettings['allow_python'].get_value(self.name) else "")
1094 Записывает в max_gpu_count значение DevicenDisplay.csettings["max_gpu_count"].get_value( self.name)
1096 Защищённый блок — try
1097   Записывает в max_gpu_count значение ( f"-MaxGPUCount={max_gpu_count}" if int(max_gpu_count) > 1 else '')
1100   Обработчик исключения — except ValueError
1101     Вызывает LOGGER.warning(f"Invalid Number of GPUs '{max_gpu_count}'")
1102     Записывает в max_gpu_count значение ''
1105 Записывает в ini_engine значение ( "-ini:Engine:" "[/Script/Engine.Engine]:" "GameEngine=/Script/DisplayCluster.DisplayClusterGameEngine" ",[/Script/Engine.Engine]:" "GameViewportClientClassName=" "/Script/DisplayCluster.DisplayClusterViewportClient" ",[/Script/Engine.UserInterfaceSettings]:" "bAllowHighDPIInGameMode=True" ",[/Script/Engine.UserInterfaceSettings]:" "bAllowHighDpiWhenUnattended=True")
1117 Записывает в ini_game значение ( "-ini:Game:" "[/Script/EngineSettings.GeneralProjectSettings]:" "bUseBorderlessWindow=True")
1122 Записывает в ini_input значение ( "-ini:Input:" "[/Script/Engine.InputSettings]:" "DefaultPlayerInputClass=/Script/DisplayCluster.DisplayClusterPlayerInput")
1128 Записывает в vproles, missing_roles значение self.get_vproles()
1130 Если missing_roles
1131   Вызывает LOGGER.error( f"{self.name}: Omitted roles not in the remote roles ini " "file which would cause UE to fail at launch: " f"{'|'.join(missing_roles)}")
1136 Записывает в vproles значение '-VPRole=' + '|'.join(vproles) if vproles else ''
1139 Записывает в session_id значение DeviceUnreal.csettings["stage_session_id"].get_value( self.name)
1141 Записывает в session_id значение f"-StageSessionId={session_id}" if session_id > 0 else ''
1144 Записывает в friendly_name значение f'-StageFriendlyName="{self.name.replace(" ", "_")}"'
1147 Записывает в unattended значение ( '-unattended' if DevicenDisplay.csettings['ndisplay_unattended'].get_value() else '')
1153 Записывает в udpm_transport_multi значение ''
1154 Если self.udpmessaging_multicast_endpoint
1155   Записывает в udpm_transport_multi значение ( '-UDPMESSAGING_TRANSPORT_MULTICAST=' f'"{self.udpmessaging_multicast_endpoint}"' )
1160 Записывает в udpm_transport_unicast значение ''
1161 Если self.udpmessaging_unicast_endpoint
1162   Записывает в udpm_transport_unicast значение ( '-UDPMESSAGING_TRANSPORT_UNICAST=' f'\"{self.udpmessaging_unicast_endpoint}\"')
1166 Записывает в udpm_transport_static значение ''
1167 Записывает в static_endpoints значение self.build_udpmessaging_static_endpoint_list()
1168 Если len(static_endpoints) > 0
1169   Записывает в udpm_transport_static значение ( '-UDPMESSAGING_TRANSPORT_STATIC=' f'\"{",".join(static_endpoints)}\"')
1174 Записывает в disable_ensures значение ( '-handleensurepercent=0' if DevicenDisplay.csettings['disable_ensures'].get_value() else '')
1179 Записывает в no_screen_messages значение ( '-NoScreenMessages' if DevicenDisplay.csettings['disable_all_screen_messages'].get_value() else '')
1185 Записывает в map_name значение self.generate_multiplayer_map_name_args(map_name)
1187 Записывает в dash_game значение "-game" if not self.is_packaged_game() else ""
1190 Записывает в args значение [ f'{uproject}', dash_game, # render nodes run in -game f'{map_name}', # map to open "-messaging", # enables messaging, needed for MultiUser "-dc_cluster", # this is a cluster node "-nosplash", # avoids splash screen "-fixedseed", # for determinism "-NoVerifyGC", # improves performance "-noxrstereo", # avoids a conflict with steam/oculus "-xrtrackingonly", # allows multi-UE SteamVR for trackers (but disallows sending frames) "-RemoteControlIsHeadless", # avoids notification window when using RemoteControlWebUI f'{additional_args}', # specified in settings f'{vproles}', # VP roles for this instance f'{friendly_name}', # Stage Friendly Name f'{session_id}', # Session ID. f'{max_gpu_count}', # Max GPU count (mGPU) f'-dc_cfg="{cfg_file}"', # nDisplay config file f'{render_api}', # RHI (dx11/dx12/vulkan) f'{render_mode}', # mono/... f'{use_all_cores}', # -useallavailablecores f'{no_texture_streaming}', # -notexturestreaming f'{no_sound}', # -nosound f'{no_mcp}', # -nomcp f'{no_loading_screen}', # -NoLoadingScreen f'{no_python}', # -DisablePython f'-dc_node={self.name}', # name of this node in the nDisplay cluster f'Log={self.log_filename}', # log file f'{ini_engine}', # Engine ini injections f'{ini_game}', # Game ini injections f'{ini_input}', # Input ini injections f'{unattended}', # -unattended f'{no_screen_messages}', # -NoScreenMessages f'{disable_ensures}', # -handleensurepercent=0 f'{udpm_transport_multi}', # -UDPMESSAGING_TRANSPORT_MULTICAST= f'{udpm_transport_unicast}', # -UDPMESSAGING_TRANSPORT_UNICAST= f'{udpm_transport_static}', # -UDPMESSAGING_TRANSPORT_STATIC= ]
1233 Записывает в shared_ip_connected_nodes значение [ node for node in self.get_connected_devices() if ip_address(node.address) == ip_address(self.address) ]
1240 Если len(shared_ip_connected_nodes)
1241   Записывает в first_cohosted_node значение sorted(shared_ip_connected_nodes, key=lambda node: node.name)[0]
1243   Если self != first_cohosted_node
1244     Вызывает args.append('-multiprocess')
1247 Если DevicenDisplay.csettings["multiplayer_mode"].get_value() == 'Listen server' and not self.is_primary()
1248   Вызывает args.extend([ '-dc_replicationserver_type listen' ])
1253 Записывает в exec_cmds значение self.csettings["ndisplay_exec_cmds"].get_value(self.name).copy()
1255 Если DevicenDisplay.csettings['disable_all_screen_messages'].get_value() and 'DisableAllScreenMessages' not in exec_cmds
1256   Вызывает exec_cmds.append('DisableAllScreenMessages')
1259 Записывает в livelink_preset_gamepath значение DevicenDisplay.csettings["livelink_preset"].get_value(self.name)
1260 Если livelink_preset_gamepath
1261   Вызывает exec_cmds.append(self.exec_command_for_livelink_preset(livelink_preset_gamepath))
1264 Записывает в exec_cmds значение [cmd for cmd in exec_cmds if len(cmd.strip())]
1266 Если len(exec_cmds)
1267   Записывает в exec_cmds_expanded значение ','.join(exec_cmds)
1268   Вызывает args.append(f'-ExecCmds="{exec_cmds_expanded}"')
1271 Если fullscreen
1272   Вызывает args.extend([ '-fullscreen', ])
1275 Иначе
1276   Вызывает args.extend([ '-windowed', '-forceres', f'WinX={win_pos[0]}', f'WinY={win_pos[1]}', f'ResX={win_res[0]}', f'ResY={win_res[1]}', ])
1285 Если headless
1286   Вызывает args.extend([ '-RenderOffscreen', ])
1291 Если CONFIG.MUSERVER_AUTO_JOIN.get_value() and self.autojoin_mu_server.get_value()
1292   Вызывает args.extend([ '-CONCERTRETRYAUTOCONNECTONERROR', '-CONCERTAUTOCONNECT'])
1296 Если CONFIG.MUSERVER_FILESHARING_ENABLED.get_value() and CONFIG.MUSERVER_FILESHARING_SRV.get_value()
1297   Записывает в filesharing значение CONFIG.MUSERVER_FILESHARING_SRV.get_value()
1298   Вызывает args.extend([ '-CONCERTFILESHARINGENABLED=1', f'-CONCERTFILESHAREPATH={filesharing}'])
1302 Записывает в mu_server значение switchboard_application.get_multi_user_server_instance()
1303 Вызывает args.extend([ f'-CONCERTSERVER="{mu_server.configured_server_name()}"', f'-CONCERTSESSION="{CONFIG.MUSERVER_SESSION_NAME.get_value()}"', f'-CONCERTDISPLAYNAME="{self.name}"', '-CONCERTISHEADLESS', ])
1311 Записывает в dp_cvars значение []
1314 Если DevicenDisplay.csettings['ndisplay_unattended'].get_value()
1315   Вызывает dp_cvars.append('Slate.bAllowNotifications=0')
1318 Если CONFIG.INSIGHTS_TRACE_ENABLE.get_value() and not self.exclude_from_insights.get_value()
1319   Вызывает LOGGER.warning(f"Unreal Insight Tracing is enabled for '{self.name}'. This may affect Unreal Engine performance.")
1321   Записывает в remote_utrace_path значение self.get_utrace_filepath()
1323   Записывает в traces значение CONFIG.INSIGHTS_TRACE_ARGS.get_value()
1325   Вызывает args.extend([ f'-tracefile="{remote_utrace_path}"', f'-trace="{traces}"' ])
1330   Если CONFIG.INSIGHTS_STAT_EVENTS.get_value()
1331     Вызывает args.append("-statnamedevents")
1334   Если any(bmtrace in traces.split(',') for bmtrace in ('bookmark','default'))
1335     Вызывает dp_cvars.append('nDisplay.sync.diag.VBlankMonitoring=1')
1338 Записывает в graphics_adapter значение DevicenDisplay.csettings["graphics_adapter"].get_value(self.name)
1339 Если graphics_adapter == 'Config'
1340   Записывает в graphics_adapter значение self.settings["config_graphics_adapter"].get_value(self.name)
1342 Если graphics_adapter >= 0
1343   Вызывает dp_cvars.append(f'r.GraphicsAdapter={graphics_adapter}')
1346 Вызывает dp_cvars.append('p.Chaos.Solver.Deterministic=1')
1348 Вызывает dp_cvars.append('LevelInstance.ForceEditorWorldMode=1')
1351 Записывает в mediaprofile_gamepath значение DevicenDisplay.csettings["mediaprofile"].get_value(self.name)
1352 Если mediaprofile_gamepath
1353   Вызывает dp_cvars.append(self.dpcvar_for_mediaprofile(mediaprofile_gamepath))
1356 Если DevicenDisplay.csettings['incremental_gc_reachability'].get_value(self.name)
1357   Вызывает dp_cvars.append('gc.AllowIncrementalReachability=1')
1364 Вызывает dp_cvars.append(f'r.pso.evictiontime={60*60}')
1367 Записывает в user_dp_cvars значение self.conform_dpcvars(self.csettings['ndisplay_dp_cvars'].get_value(self.name))
1368 Записывает в dp_cvars значение self.add_or_override_cvars(dp_cvars, user_dp_cvars)
1371 Если len(dp_cvars)
1372   Вызывает args.append(f"-DPCVars=\"{','.join(dp_cvars)}\"")
1375 Вызывает args.append(self.csettings['logging'].get_command_line_arg( override_device_name=self.name))
1378 Записывает в path_to_exe значение self.generate_exe_path()
1379 Записывает в args_expanded значение ' '.join(args)
1381 Вызывает self.settings['ue_command_line'].update_value( f"{path_to_exe} {args_expanded}")
1384 Возвращает path_to_exe, args_expanded
```

<a id="sym-2113542"></a>

## on_send_file_complete

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1386 · function

```
on_send_file_complete(self, message)
```

AST · строки 1386–1430

```
1387 Защищённый блок — try
1388   Записывает в destination значение message['destination']
1389   Записывает в succeeded значение message['bAck']
1390   Записывает в error значение message.get('error')
1391   Обработчик исключения — except KeyError
1392     Вызывает LOGGER.error( f'Error parsing "send file complete" response ({message})')
1394     Завершает вызов без значения
1396 Записывает в ext значение os.path.splitext(destination)[1].lower()
1398 Если (ext == '.uasset') and self.pending_transfer_uasset
1399   Записывает в self.pending_transfer_uasset значение False
1400   Если succeeded
1401     Вызывает LOGGER.info( f"{self.name}: nDisplay uasset successfully transferred " f"to {destination} on host")
1404   Иначе
1405     Вызывает LOGGER.error( f"{self.name}: nDisplay uasset transfer failed: {error}")
1407 Иначе, если (ext == '.ndisplay') and self.pending_transfer_cfg
1408   Записывает в self.pending_transfer_cfg значение False
1409   Записывает в self.path_to_config_on_host значение destination
1410   Если succeeded
1411     Вызывает LOGGER.info( f"{self.name}: nDisplay config file successfully " f"transferred to {destination} on host")
1414   Иначе
1415     Вызывает LOGGER.error( f"{self.name}: nDisplay config file transfer " f"failed: {error}")
1418 Иначе
1419   Вызывает LOGGER.error( f"{self.name}: Unexpected send file completion " f"for {destination}")
1422   Завершает вызов без значения
1424 Если not (self.pending_transfer_cfg or self.pending_transfer_uasset)
1426   Если DevicenDisplay.csettings['minimize_before_launch'].get_value( True)
1428     Вызывает self.minimize_windows()
1430   Вызывает super().launch(map_name=self.map_name_to_launch)
```

<a id="sym-2113543"></a>

## on_get_sync_status

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1432 · function

```
on_get_sync_status(self, message)
```

AST · строки 1432–1435

```
1433 Операция — ''' Called when 'get sync status' is received. '''
1434 Вызывает self.__class__.ndisplay_monitor.on_get_sync_status( device=self, message=message)
```

<a id="sym-2113544"></a>

## refresh_mosaics

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1437 · function

```
refresh_mosaics(self)
```

AST · строки 1437–1441

```
1438 Операция — ''' Request that the listener update its cached mosaic topologies. '''
1439 Если self.unreal_client.is_connected
1440   Записывает в _, msg значение message_protocol.create_refresh_mosaics_message()
1441   Вызывает self.unreal_client.send_message(msg)
```

<a id="sym-2113545"></a>

## on_refresh_mosaics

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1443 · function

```
on_refresh_mosaics(self, message)
```

AST · строки 1443–1453

```
1444 Защищённый блок — try
1445   Если message['bAck'] is True
1446     Завершает вызов без значения
1447   Иначе, если message['error'] == 'Duplicate'
1448     Вызывает LOGGER.warning('Duplicate "refresh mosaics" command ignored')
1449   Иначе
1450     Вызывает LOGGER.error(f'"refresh mosaics" command rejected ({message})')
1451   Обработчик исключения — except KeyError
1452     Вызывает LOGGER.error( f'Error parsing "refresh mosaics" response ({message})')
```

<a id="sym-2113546"></a>

## get_primary_node_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1455 · function

```
get_primary_node_device(self)
```

AST · строки 1455–1458

```
1456 Цикл — for device in self.active_unreal_devices
1457   Если device.device_type == 'nDisplay' and device.is_primary()
1458     Возвращает device
```

<a id="sym-2113547"></a>

## is_primary

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1460 · function

```
is_primary(self)
```

AST · строки 1460–1462

```
1461 Операция — '''Check if the device is the primary or not'''
1462 Возвращает self.name == DevicenDisplay.csettings['primary_device_name'].get_value()
```

<a id="sym-2113548"></a>

## select_as_primary

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1464 · function

```
select_as_primary(self)
```

AST · строки 1464–1466

```
1465 Операция — ''' Selects this node as the primary node in the nDisplay cluster '''
1466 Вызывает self.__class__.select_device_as_primary(self)
```

<a id="sym-2113549"></a>

## package_game

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1468 · function

```
uuid.UUID package_game( self, clientconfig: PackagingClientConfig = PackagingClientConfig.Default, dryrun: bool = False)
```

AST · строки 1468–1561

```
1472 Операция — ''' Packages the game using default settings '''
1476 Записывает в outdir значение Path(self.get_packaged_game_path())
1479 Если outdir.exists()
1480   Если outdir.is_file()
1481     Записывает в outdir значение outdir.parent
1482 Иначе
1484   Записывает в is_surely_dir значение str(outdir).endswith(Path().anchor)
1485   Записывает в could_be_file значение not is_surely_dir
1486   Если could_be_file
1487     Записывает в outdir значение outdir.parent
1489 Если outdir == Path("")
1490   Выбрасывает исключение — raise FileNotFoundError("Invalid Packaged Game Path")
1492 Записывает в program_name значение UnrealJobs.PackageGame.value
1496 Если self.program_start_queue.running_programs_count()
1497   Выбрасывает исключение — raise PermissionError("Another task is already running. Please try again later.")
1501 Если sys.platform.startswith('linux')
1502   Записывает в platform значение 'Linux'
1503 Иначе, если sys.platform.startswith('darwin')
1504   Записывает в platform значение 'Mac'
1505 Иначе
1506   Записывает в platform значение 'Win64'
1508 Если clientconfig == PackagingClientConfig.Default
1509   Записывает в clientconfigarg значение ''
1510 Иначе
1511   Записывает в clientconfigarg значение f'-clientconfig={clientconfig.value}'
1513 Записывает в args значение [ 'BuildCookRun', f'-project="{CONFIG.UPROJECT_PATH.get_value(self.name)}"', '-noP4', f'-platform={platform}', clientconfigarg, '-cook', '-allmaps', '-build', '-stage', '-pack', '-archive', f'-archivedirectory="{str(outdir)}"' ]
1528 Записывает в prog_exe значение "RunUAT"
1530 Если sys.platform.startswith('win')
1531   Обновляет prog_exe операцией += с ".bat"
1532 Иначе
1533   Обновляет prog_exe операцией += с ".sh"
1535 Записывает в prog_path значение str(Path(CONFIG.ENGINE_DIR.get_value(self.name)).parent / prog_exe)
1536 Записывает в prog_args значение ' '.join(args)
1538 Если dryrun
1539   Возвращает uuid.uuid4()
1541 Вызывает LOGGER.info(f'Packaging "{self.name}" with command: {prog_path} {prog_args}')
1543 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=prog_path, prog_args=prog_args, prog_name=program_name, caller=self.name, update_clients_with_stdout=True, )
1551 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
1561 Возвращает puuid
```

<a id="sym-2113550"></a>

## extract_configexport_from_uasset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1564 · function

```
str extract_configexport_from_uasset(cls, cfg_file)
```

AST · строки 1564–1578

```
1565 Операция — ''' Extract the configexport from the config uasset '''
1568 В контексте — with open(cfg_file, 'rb') as file
1569   Записывает в aparser значение UassetParser(file)
1574   Цикл — for assetdata in aparser.aregdata
1575     Если assetdata.ObjectClassName in DeviceUnreal.NDISPLAY_CLASS_NAMES
1576       Возвращает assetdata.tags['ConfigExport']
1578 Выбрасывает исключение — raise ValueError('Invalid nDisplay config .uasset')
```

<a id="sym-2113551"></a>

## select_device_as_primary

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1581 · function

```
select_device_as_primary(cls, device)
```

AST · строки 1581–1594

```
1582 Операция — ''' Selects the given devices as the primary of the nDisplay cluster'''
1584 Вызывает DevicenDisplay.csettings['primary_device_name'].update_value( device.name)
1587 Записывает в devices значение [ dev for dev in cls.active_unreal_devices if dev.device_type == 'nDisplay']
1591 Цикл — for dev in devices
1592   Если dev.widget
1593     Записывает в checked значение (dev.name == device.name)
1594     Вызывает dev.widget.primary_button.setChecked(checked)
```

<a id="sym-2113552"></a>

## apply_local_overrides_to_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1597 · function

```
apply_local_overrides_to_config(cls, cfg_content, cfg_ext)
```

AST · строки 1597–1694

```
1598 Операция — ''' Applies supported local settings overrides to configuration '''
1600 Если cfg_ext.lower() != '.ndisplay'
1601   Возвращает cfg_content
1603 Записывает в data значение json.loads(cfg_content)
1605 Записывает в configversion значение float(data['nDisplay']['version'])
1606 Записывает в primaryNodeKey значение 'masterNode' if configversion < 5.0 else 'primaryNode'
1611 Записывает в nodes значение data['nDisplay']['cluster']['nodes']
1613 Записывает в primaryNodeId значение data['nDisplay']['cluster'][primaryNodeKey]['id']
1615 Записывает в activenodes значение {}
1617 Записывает в devices значение [ dev for dev in cls.active_unreal_devices if dev.device_type == 'nDisplay' or str(dev.device_type).startswith('nDisplay')]
1621 Записывает в shown_unknown_node_warning значение False
1623 Цикл — for device in devices: # We exclude devices by disconnecting from them
1625   Если device.is_disconnected
1626     Переходит к следующей итерации — continue
1629   Записывает в node значение nodes.get(device.name, None)
1633   Если node is None
1634     Вызывает LOGGER.error( f'Skipped "{device.name}" because it did not match any ' 'node in the nDisplay configuration')
1638     Если not shown_unknown_node_warning
1639       Записывает в shown_unknown_node_warning значение True
1640       Вызывает QtWidgets.QMessageBox.warning( None, 'Unknown nDisplay Node', 'One or more nDisplay devices have names that do not ' 'correspond to nodes in the configuration. This may ' 'prevent the cluster from launching correctly. Refer ' 'to the log for more details.')
1647     Переходит к следующей итерации — continue
1650   Записывает в node['host'] значение device.address
1653   Записывает в activenodes[device.name] значение node
1656   Если (device.name == DevicenDisplay.csettings['primary_device_name'].get_value())
1657     Записывает в primaryNodeId значение device.name
1660   Записывает в graphics_adapter значение DevicenDisplay.csettings['graphics_adapter'].get_value(device.name)
1661   Если graphics_adapter != 'Config'
1662     Записывает в node['graphicsAdapter'] значение int(graphics_adapter)
1664 Записывает в data['nDisplay']['cluster']['nodes'] значение activenodes
1665 Записывает в data['nDisplay']['cluster'][primaryNodeKey]['id'] значение primaryNodeId
1670 Записывает в render_sync_policy значение DevicenDisplay.csettings['render_sync_policy'].get_value()
1672 Записывает в new_rsp значение data['nDisplay']['cluster']['sync']['renderSyncPolicy']
1674 Если render_sync_policy == 'Nvidia'
1676   Записывает в new_rsp['type'] значение 'Nvidia'
1677   Записывает в new_rsp['parameters'] значение { "SwapGroup": "1", "SwapBarrier": "1" }
1682 Иначе, если render_sync_policy == 'Ethernet'
1684   Записывает в new_rsp['type'] значение 'Ethernet'
1685   Записывает в new_rsp['parameters'] значение {}
1687 Иначе, если render_sync_policy == 'None'
1689   Записывает в new_rsp['type'] значение 'None'
1690   Записывает в new_rsp['parameters'] значение {}
1692 Записывает в data['nDisplay']['cluster']['sync']['renderSyncPolicy'] значение new_rsp
1694 Возвращает json.dumps(data)
```

<a id="sym-2113553"></a>

## parse_config_uasset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1697 · function

```
parse_config_uasset(cls, cfg_file)
```

AST · строки 1697–1700

```
1698 Операция — ''' Parses nDisplay config file of type uasset '''
1699 Записывает в jsstr значение cls.extract_configexport_from_uasset(cfg_file)
1700 Возвращает cls.parse_config_json_string(jsstr)
```

<a id="sym-2113554"></a>

## parse_config_json_string

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1703 · function

```
parse_config_json_string(cls, jsstr)
```

AST · строки 1703–1745

```
1704 Операция — '''
    Parses nDisplay config JSON string, returning (nodes, uasset_path).
    '''
1708 Записывает в js значение json.loads(jsstr)
1710 Записывает в config значение DisplayConfig()
1712 Записывает в configversion значение float(js['nDisplay']['version'])
1713 Записывает в primaryNodeKey значение 'masterNode' if configversion < 5.0 else 'primaryNode'
1715 Записывает в cnodes значение js['nDisplay']['cluster']['nodes']
1716 Записывает в primaryNode значение js['nDisplay']['cluster'][primaryNodeKey]
1717 Записывает в config.uasset_path значение js['nDisplay'].get('assetPath')
1719 Цикл — for name, cnode in cnodes.items()
1720   Записывает в kwargs значение {"ue_command_line": ""}
1722   Записывает в winx значение int(cnode['window'].get('x', 0))
1723   Записывает в winy значение int(cnode['window'].get('y', 0))
1724   Записывает в resx значение int(cnode['window'].get('w', 0))
1725   Записывает в resy значение int(cnode['window'].get('h', 0))
1727   Записывает в kwargs["window_position"] значение (winx, winy)
1728   Записывает в kwargs["window_resolution"] значение (resx, resy)
1730   Записывает в kwargs["fullscreen"] значение bool(cnode.get('fullScreen', False))
1731   Записывает в kwargs["headless"] значение bool(cnode.get('renderHeadless', False))
1732   Записывает в kwargs["config_graphics_adapter"] значение int(cnode.get('graphicsAdapter', -1))
1734   Записывает в primary значение True if primaryNode['id'] == name else False
1736   Вызывает config.nodes.append({ "name": name, "address": cnode['host'], "primary": primary, "port_ce": int(primaryNode['ports']['ClusterEventsJson']), "port_ce_binary": int(primaryNode['ports']['ClusterEventsBinary']), "kwargs": kwargs, })
1745 Возвращает config
```

<a id="sym-2113555"></a>

## parse_config_json

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1748 · function

```
parse_config_json(cls, cfg_file)
```

AST · строки 1748–1751

```
1749 Операция — ''' Parses nDisplay config file of type json '''
1750 Записывает в jsstr значение open(cfg_file, 'r').read()
1751 Возвращает cls.parse_config_json_string(jsstr)
```

<a id="sym-2113556"></a>

## parse_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1754 · function

```
DisplayConfig parse_config(cls, cfg_file)
```

AST · строки 1754–1766

```
1755 Операция — '''
    Parses an nDisplay file and returns the nodes with the relevant
    information.
    '''
1759 Записывает в ext значение os.path.splitext(cfg_file)[1].lower()
1761 Если ext == '.ndisplay'
1762   Возвращает cls.parse_config_json(cfg_file)
1763 Иначе, если ext == '.uasset'
1764   Возвращает cls.parse_config_uasset(cfg_file)
1766 Выбрасывает исключение — raise Exception(f'Unknown config extension "{ext}"')
```

<a id="sym-2113557"></a>

## update_settings_controlled_by_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1768 · function

```
update_settings_controlled_by_config(self, cfg_file)
```

AST · строки 1768–1799

```
1769 Операция — '''
    Updates settings that are exclusively controlled by the config file.
    '''
1772 Защищённый блок — try
1773   Записывает в config значение self.__class__.parse_config(cfg_file)
1774   Обработчик исключения — except Exception as e
1775     Вызывает LOGGER.error(f"Error parsing config file {cfg_file}: {e}")
1776     Завершает вызов без значения
1778 Записывает в self.bp_object_path значение config.uasset_path
1779 Записывает в nodes значение config.nodes
1782 Защищённый блок — try
1783   Записывает в menode значение next(node for node in nodes if node['name'] == self.name)
1784   Обработчик исключения — except StopIteration
1785     Вызывает LOGGER.error(f"{self.name} not found in config file {cfg_file}")
1786     Завершает вызов без значения
1788 Записывает в self.nodeconfig значение menode
1790 Вызывает self.settings['window_position'].update_value( menode['kwargs'].get("window_position", (0, 0)))
1792 Вызывает self.settings['window_resolution'].update_value( menode['kwargs'].get("window_resolution", (100, 100)))
1794 Вызывает self.settings['fullscreen'].update_value( menode['kwargs'].get("fullscreen", False))
1796 Вызывает self.settings['headless'].update_value( menode['kwargs'].get("headless", False))
1798 Вызывает self.settings['config_graphics_adapter'].update_value( menode['kwargs'].get("config_graphics_adapter", -1))
```

<a id="sym-2113558"></a>

## get_connected_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1801 · function

```
get_connected_devices(self)
```

AST · строки 1801–1809

```
1802 Операция — ''' Returns a list with the connected devices/nodes
    '''
1804 Записывает в nodes значение []
1805 Цикл — for device in self.active_unreal_devices
1806   Записывает в is_device_connected значение (device.status == DeviceStatus.CLOSED) or (device.status == DeviceStatus.OPEN)
1807   Если (device.device_type == "nDisplay") and is_device_connected
1808     Вызывает nodes.append(device)
1809 Возвращает nodes
```

<a id="sym-2113559"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1811 · function

```
launch(self, map_name)
```

AST · строки 1811–1916

```
1813 Если not self.check_settings_valid()
1814   Вызывает LOGGER.error(f"{self.name}: Not launching due to invalid settings")
1815   Вызывает self.widget._close()
1816   Завершает вызов без значения
1819 Записывает в nodes значение self.get_connected_devices()
1821 Операция — assert len(nodes) > 0
1823 Записывает в primary_name значение DevicenDisplay.csettings['primary_device_name'].get_value()
1824 Записывает в primary значение None
1826 Цикл — for node in nodes
1827   Если node.name == primary_name
1828     Записывает в primary значение node
1829     Выходит из ближайшего цикла или switch — break
1832 Если primary is None
1833   Вызывает nodes[0].select_as_primary()
1836 Записывает в self.map_name_to_launch значение map_name
1839 Записывает в cfg_file значение DevicenDisplay.csettings['ndisplay_config_file'].get_value( self.name)
1841 Защищённый блок — try
1842   Вызывает self.update_settings_controlled_by_config(cfg_file)
1843   Обработчик исключения — except Exception
1844     Вызывает LOGGER.error( f"{self.name}: Could not update from '{cfg_file}' before " "launch. \n\n=== Traceback BEGIN ===\n" f"{traceback.format_exc()}=== Traceback END ===\n")
1848     Вызывает self.widget._close()
1849     Завершает вызов без значения
1852 Если not os.path.exists(cfg_file)
1853   Вызывает LOGGER.error( f"{self.name}: Could not find nDisplay config file " f"at {cfg_file}")
1856   Вызывает self.widget._close()
1857   Завершает вызов без значения
1859 Записывает в cfg_ext значение os.path.splitext(cfg_file)[1].lower()
1863 Если cfg_ext == '.uasset'
1864   Записывает в cfg_ext значение '.ndisplay'
1865   Записывает в cfg_content значение self.__class__.extract_configexport_from_uasset( cfg_file).encode('utf-8')
1867 Иначе
1868   В контексте — with open(cfg_file, 'rb') as f
1869     Записывает в cfg_content значение f.read()
1872 Защищённый блок — try
1873   Записывает в cfg_content значение self.__class__.apply_local_overrides_to_config( cfg_content, cfg_ext).encode('utf-8')
1875   Обработчик исключения — except Exception
1876     Вызывает LOGGER.error( 'Could not parse config data when trying to override with ' 'local settings')
1879     Вызывает self.widget._close()
1880     Завершает вызов без значения
1882 Записывает в cfg_destination значение f"%TEMP%/ndisplay/%RANDOM%{cfg_ext}"
1884 Записывает в self.pending_transfer_cfg значение True
1885 Записывает в _, cfg_msg значение message_protocol.create_send_filecontent_message( cfg_content, cfg_destination)
1887 Вызывает self.unreal_client.send_message(cfg_msg)
1889 Записывает в overwrite_ndc значение DevicenDisplay.csettings['overwrite_remote_ndc_asset'].get_value(self.name)
1892 Если overwrite_ndc and self.bp_object_path and not self.is_packaged_game()
1893   Записывает в local_project_path значение os.path.dirname( CONFIG.UPROJECT_PATH.get_value())
1895   Записывает в dest_project_path значение os.path.dirname( CONFIG.UPROJECT_PATH.get_value(self.name))
1898   Записывает в local_uasset_path значение CONFIG.ue_plugin_mgr.content_to_file_path( PurePosixPath(self.bp_object_path)).with_suffix('.uasset')
1901   Записывает в uasset_project_relative значение os.path.relpath(local_uasset_path, local_project_path)
1904   Записывает в dest_uasset_path значение os.path.join(dest_project_path, uasset_project_relative)
1907   Если os.path.isfile(local_uasset_path)
1908     Записывает в self.pending_transfer_uasset значение True
1909     Записывает в _, uasset_msg значение message_protocol.create_send_file_message( str(local_uasset_path), dest_uasset_path, force_overwrite=True)
1912     Вызывает self.unreal_client.send_message(uasset_msg)
1913   Иначе
1914     Вызывает LOGGER.warning( f'{self.name}: Could not find nDisplay ' f'uasset at {local_uasset_path}')
```

<a id="sym-2113560"></a>

## plug_into_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1919 · function

```
plug_into_ui(cls, menubar, tabs)
```

AST · строки 1919–1939

```
1920 Операция — '''
    Implementation of base class function that allows plugin to inject
    UI elements.
    '''
1924 Вызывает cls.create_monitor_if_necessary()
1927 Если not cls.ndisplay_monitor_ui
1928   Записывает в cls.ndisplay_monitor_ui значение nDisplayMonitorUI(parent=tabs, monitor=cls.ndisplay_monitor)
1929   Вызывает cls.ndisplay_monitor_ui.replace_exec_history(DevicenDisplay.csettings['cluster_exec_history'].get_value())
1930   Вызывает cls.ndisplay_monitor_ui.signal_exec_history_changed.connect(lambda: cls._handle_exec_history_changed())
1933 Если not cls.ndisplay_tools_ui
1934   Записывает в cls.ndisplay_tools_ui значение nDisplayToolsUI( parent=tabs, plugin_ndisplay=cls)
1938 Вызывает tabs.addTab(cls.ndisplay_monitor_ui, 'nDisplay &Monitor')
1939 Вызывает tabs.addTab(cls.ndisplay_tools_ui, 'nDisplay &Tools')
```

<a id="sym-2113561"></a>

## _handle_exec_history_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1942 · function

```
_handle_exec_history_changed(cls)
```

AST · строки 1942–1945

```
1943 Если cls.ndisplay_monitor_ui
1944   Вызывает DevicenDisplay.csettings['cluster_exec_history'].update_value( list(cls.ndisplay_monitor_ui.exec_history.values()))
```

<a id="sym-2113562"></a>

## added_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1948 · function

```
added_device(cls, device)
```

AST · строки 1948–1958

```
1949 Операция — '''
    Implementation of base class function. Called when one of our plugin
    devices has been added.
    '''
1953 Вызывает super().added_device(device)
1955 Если not cls.ndisplay_monitor
1956   Завершает вызов без значения
1958 Вызывает cls.ndisplay_monitor.added_device(device)
```

<a id="sym-2113563"></a>

## removed_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1961 · function

```
removed_device(cls, device)
```

AST · строки 1961–1971

```
1962 Операция — '''
    Implementation of base class function. Called when one of our plugin
    devices has been removed.
    '''
1966 Вызывает super().removed_device(device)
1968 Если not cls.ndisplay_monitor
1969   Завершает вызов без значения
1971 Вызывает cls.ndisplay_monitor.removed_device(device)
```

<a id="sym-2113564"></a>

## send_cluster_event

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 1974 · function

```
send_cluster_event(cls, devices: List[DeviceUnreal], cluster_event)
```

AST · строки 1974–2018

```
1975 Операция — '''
    Sends a cluster event (to the primary node, which will replicate to the rest
    of the cluster).
    '''
1982 Записывает в primary значение None
1984 Цикл — for device in devices
1985   Если (device.name == DevicenDisplay.csettings[ 'primary_device_name'].get_value())
1988     Записывает в primary значение device
1989     Выходит из ближайшего цикла или switch — break
1991 Если primary is None
1992   Вызывает LOGGER.warning('Could not find primary device when trying to send ' 'cluster event. Please make sure the primary ' 'device is marked as such.')
1995   Выбрасывает исключение — raise ValueError
1997 Если not primary.is_connected_and_authenticated()
1998   Вызывает LOGGER.warning('Primary node must be connected and running to send a cluster event')
1999   Выбрасывает исключение — raise ValueError
2001 Если not primary.program_start_queue.running_programs_named(UnrealJobs.Unreal.value)
2002   Вызывает LOGGER.warning('Primary node must be connected and running to send a cluster event')
2003   Выбрасывает исключение — raise ValueError
2005 Записывает в msg значение bytes(json.dumps(cluster_event), 'utf-8')
2006 Записывает в msg значение struct.pack('I', len(msg)) + msg
2011 Записывает в port значение primary.nodeconfig['port_ce']
2014 Записывает в address значение primary.address
2016 Записывает в sock значение socket.socket(socket.AF_INET, socket.SOCK_STREAM)
2017 Вызывает sock.connect((address, port))
2018 Вызывает sock.send(msg)
```

<a id="sym-2113565"></a>

## soft_kill_cluster

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2021 · function

```
soft_kill_cluster(cls, devices)
```

AST · строки 2021–2033

```
2022 Операция — ''' Kills the cluster by sending a message to the primary. '''
2023 Вызывает LOGGER.info('Issuing nDisplay cluster soft kill')
2025 Записывает в quit_event значение { "bIsSystemEvent": "true", "Category": "nDisplay", "Type": "control", "Name": "quit", "Parameters": {}, }
2033 Вызывает cls.send_cluster_event(devices, quit_event)
```

<a id="sym-2113566"></a>

## console_exec_cluster

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2036 · function

```
console_exec_cluster(cls, devices, exec_str, executor='')
```

AST · строки 2036–2051

```
2037 Операция — ''' Executes a console command on the cluster. '''
2038 Вызывает LOGGER.info(f"Issuing nDisplay cluster console exec: '{exec_str}'")
2040 Записывает в exec_event значение { "bIsSystemEvent": "true", "Category": "nDisplay", "Type": "control", "Name": "console exec", "Parameters": { "ExecString": exec_str, "Executor": executor, }, }
2051 Вызывает cls.send_cluster_event(devices, exec_event)
```

<a id="sym-2113567"></a>

## close_all

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2054 · function

```
close_all(cls, devices)
```

AST · строки 2054–2062

```
2055 Операция — ''' Closes all devices in the plugin '''
2056 Защищённый блок — try
2057   Вызывает cls.soft_kill_cluster(devices)
2059   Цикл — for device in devices
2060     Вызывает device.device_qt_handler.signal_device_closing.emit(device)
2061   Обработчик исключения — except Exception
2062     Вызывает LOGGER.warning("Could not soft kill the cluster")
```

<a id="sym-2113568"></a>

## close_all_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2069 · function

```
close_all_devices(cls, devices: list[DevicenDisplay])
```

AST · строки 2069–2114

```
2070 Операция — '''
    Override to use nDisplay's cluster-aware shutdown with timeout fallback. First tries cluster soft kill, then falls back to individual closes after timeout. Uses half the configured timeout for each phase to keep total time consistent. '''
2075 Если not devices
2076   Завершает вызов без значения
2078 Записывает в full_timeout значение DeviceUnreal.csettings['soft_kill_timeout'].get_value()
2079 Записывает в cluster_timeout значение full_timeout / 2.0
2081 Защищённый блок — try: # Issue cluster command, which is preferred because it issues the quit command at the same time on all # nodes which helps normal shutdown without thread barrier related deadlocks.
2084   Вызывает cls.soft_kill_cluster(devices)
2089   Записывает в cls._devices_pending_shutdown значение devices.copy()
2092   Если cls._cluster_shutdown_timer
2093     Вызывает cls._cluster_shutdown_timer.stop()
2094     Записывает в cls._cluster_shutdown_timer значение None
2097   Записывает в cls._cluster_shutdown_timer значение QtCore.QTimer()
2098   Вызывает cls._cluster_shutdown_timer.timeout.connect(cls._on_cluster_shutdown_timeout)
2099   Вызывает cls._cluster_shutdown_timer.setSingleShot(True)
2100   Вызывает cls._cluster_shutdown_timer.start(int(cluster_timeout * 1000))
2103   Цикл — for device in devices
2104     Защищённый блок — try
2105       Если device.status in (DeviceStatus.OPEN, DeviceStatus.READY)
2106         Записывает в device.status значение DeviceStatus.CLOSING
2107       Обработчик исключения — except Exception
2108         Операция — pass
2110   Обработчик исключения — except Exception
2111     Вызывает LOGGER.warning("Cluster event for shutdown could not be issued, falling back to immediate device close")
2114     Вызывает cls._close_nodes_individually(devices)
```

<a id="sym-2113569"></a>

## _on_cluster_shutdown_timeout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2117 · function

```
_on_cluster_shutdown_timeout(cls)
```

AST · строки 2117–2133

```
2118 Операция — '''Called after timeout - check if devices are still running and force close if needed'''
2119 Если not cls._devices_pending_shutdown
2120   Завершает вызов без значения
2123 Записывает в devices_still_running значение []
2124 Цикл — for device in cls._devices_pending_shutdown: # Check if device is still in CLOSING state (meaning cluster shutdown didn't complete)
2126   Если device.status == DeviceStatus.CLOSING
2127     Вызывает devices_still_running.append(device)
2129 Если devices_still_running
2130   Вызывает cls._close_nodes_individually(devices_still_running)
2132 Вызывает cls._devices_pending_shutdown.clear()
2133 Записывает в cls._cluster_shutdown_timer значение None
```

<a id="sym-2113570"></a>

## _close_nodes_individually

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2136 · function

```
_close_nodes_individually(cls, devices)
```

AST · строки 2136–2147

```
2137 Операция — '''Force close individual devices using the standard close mechanism with remaining timeout'''
2138 Записывает в full_timeout значение DeviceUnreal.csettings['soft_kill_timeout'].get_value()
2139 Записывает в remaining_timeout значение full_timeout / 2.0
2141 Цикл — for device in devices
2142   Защищённый блок — try: # Call device.close() directly with the remaining timeout
2144     Если device.status in (DeviceStatus.OPEN, DeviceStatus.READY, DeviceStatus.CLOSING)
2145       Вызывает device.close(soft_kill_timeout=remaining_timeout)
2146     Обработчик исключения — except Exception
2147       Операция — pass
```

<a id="sym-2113571"></a>

## all_devices_added

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2151 · function

```
all_devices_added(cls)
```

AST · строки 2151–2196

```
2152 Операция — ''' Device interface implementation '''
2154 Вызывает super().all_devices_added()
2156 Записывает в devices значение [dev for dev in cls.active_unreal_devices if dev.device_type == 'nDisplay']
2160 Если len(devices) == 0
2161   Завершает вызов без значения
2164 Записывает в primary_device_name значение DevicenDisplay.csettings['primary_device_name'].get_value()
2165 Записывает в primary_found значение False
2167 Цикл — for device in devices
2168   Если device.name == primary_device_name
2169     Записывает в primary_found значение True
2170     Выходит из ближайшего цикла или switch — break
2174 Если not primary_found
2176   Записывает в cfg_file значение DevicenDisplay.csettings['ndisplay_config_file'].get_value()
2178   Защищённый блок — try
2179     Записывает в config значение DevicenDisplay.parse_config(cfg_file)
2180     Обработчик исключения — except (IndexError, KeyError)
2181       Вызывает LOGGER.error(f"Error parsing nDisplay config file {cfg_file}")
2182       Завершает вызов без значения
2184   Цикл — for node in config.nodes
2185     Если node['primary']
2186       Цикл — for device in devices
2187         Если node['name'] == device.name
2188           Вызывает cls.select_device_as_primary(device)
2189           Записывает в primary_found значение True
2190           Выходит из ближайшего цикла или switch — break
2191       Выходит из ближайшего цикла или switch — break
2194   Если not primary_found
2195     Вызывает LOGGER.error('Could not find or assign primary device in the ' f'current devices and config file "{cfg_file}"')
```

<a id="sym-2113572"></a>

## device_widget_registered

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2198 · function

```
device_widget_registered(self, device_widget)
```

AST · строки 2198–2209

```
2199 Операция — ''' Device interface method '''
2201 Вызывает super().device_widget_registered(device_widget)
2204 Вызывает device_widget.signal_device_widget_primary.connect( self.select_as_primary)
2209 Вызывает device_widget.primary_button.setChecked(self.is_primary())
```

<a id="sym-2113573"></a>

## on_device_name_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2211 · function

```
on_device_name_changed(self, new_name)
```

AST · строки 2211–2214

```
2212 Вызывает super().on_device_name_changed(new_name)
2213 Если self.__class__.ndisplay_monitor
2214   Вызывает self.__class__.ndisplay_monitor.update_device_name_and_address(self)
```

<a id="sym-2113574"></a>

## on_address_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2216 · function

```
on_address_changed(self, new_address)
```

AST · строки 2216–2220

```
2217 Вызывает super().on_address_changed(new_address)
2219 Если self.__class__.ndisplay_monitor
2220   Вызывает self.__class__.ndisplay_monitor.update_device_name_and_address(self)
```

<a id="sym-2113575"></a>

## _on_listener_connected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2225 · function

```
None _on_listener_connected(self)
```

AST · строки 2225–2228

```
2226 Вызывает super()._on_listener_connected()
2227 Если self.__class__.ndisplay_monitor
2228   Вызывает self.__class__.ndisplay_monitor.on_device_connected(device=self)
```

<a id="sym-2113576"></a>

## on_listener_disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2230 · function

```
None on_listener_disconnect(self, unexpected=False, exception=None)
```

AST · строки 2230–2233

```
2231 Вызывает super().on_listener_disconnect(unexpected, exception)
2232 Если self.__class__.ndisplay_monitor
2233   Вызывает self.__class__.ndisplay_monitor.on_device_disconnected(device=self)
```

<a id="sym-2113577"></a>

## on_unreal_started

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplay/plugin_ndisplay.py, строка 2235 · function

```
None on_unreal_started(self)
```

AST · строки 2235–2240

```
2236 Вызывает super().on_unreal_started()
2240 Вызывает self.disable_fso()
```

<a id="sym-2113578"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 18 · function

```
__init__(self, xml_path)
```

AST · строки 18–24

```
19 Записывает в self._file_path значение xml_path
20 Записывает в self._tree значение None
21 Записывает в self._root значение None
22 Записывает в self._ns значение {"bg": "http://www.epicgames.com/BuildGraph"}
23 Записывает в self._properties значение { "RootDir": str(Path(CONFIG.ENGINE_DIR.get_value()).parent) }
24 Вызывает self._load_xml()
```

<a id="sym-2113579"></a>

## _load_xml

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 26 · function

```
_load_xml(self)
```

AST · строки 26–39

```
27 Операция — ''' Attempts to load and parse the an XML file '''
29 Защищённый блок — try
30   Записывает в self._tree значение ET.parse(self._file_path)
31   Записывает в self._root значение self._tree.getroot()
33   Обновляет self._properties операцией |= с { prop.attrib["Name"]: prop.attrib["Value"] for prop in self._root.findall(".//bg:Property", self._ns)}
36   Обработчик исключения — except
37     Записывает в self._tree значение None
38     Записывает в self._root значение None
39     Вызывает LOGGER.error(f"Could not read test file: '{self._file_path}'")
```

<a id="sym-2113580"></a>

## parse_test

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 42 · function

```
"nDisplayTest" parse_test(cls, file_path)
```

AST · строки 42–49

```
43 Операция — ''' Parses an nDisplay test file into a test wrapper '''
45 Защищённый блок — try
46   Возвращает cls(file_path) if os.path.exists(file_path) else None
47   Обработчик исключения — except Exception
48     Вызывает LOGGER.error(f"Couldn't parse nDisplay test file: {file_path}")
49     Возвращает None
```

<a id="sym-2113581"></a>

## duplicate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 51 · function

```
"nDisplayTest" duplicate(self)
```

AST · строки 51–62

```
52 Операция — ''' Duplicates this instance, returns the new one '''
54 Записывает в root_clone значение copy.deepcopy(self._root)
55 Записывает в cls значение self.__class__
56 Записывает в instance значение cls.__new__(cls)
57 Записывает в instance._tree значение ET.ElementTree(root_clone)
58 Записывает в instance._root значение root_clone
59 Записывает в instance._file_path значение self._file_path
60 Записывает в instance._ns значение self._ns
61 Записывает в instance._properties значение self._properties
62 Возвращает instance
```

<a id="sym-2113582"></a>

## update_properties

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 64 · function

```
update_properties(self, updates: dict[str, str])
```

AST · строки 64–77

```
65 Операция — ''' Updates properties with the new values (in memory) '''
68 Записывает в prop_map значение { prop.attrib.get("Name"): prop for prop in self._root.findall('.//bg:Property', self._ns) }
74 Цикл — for name, new_val in updates.items()
75   Записывает в prop значение prop_map.get(name)
76   Если prop is not None
77     Вызывает prop.set("Value", new_val)
```

<a id="sym-2113583"></a>

## to_string

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 79 · function

```
to_string(self)
```

AST · строки 79–82

```
80 Операция — ''' Returns current XML data as string '''
81 Вызывает ET.register_namespace('', "http://www.epicgames.com/BuildGraph")
82 Возвращает ET.tostring(self._root, encoding='utf-8', xml_declaration=True).decode('utf-8') if self.is_valid() else None
```

<a id="sym-2113584"></a>

## to_bytes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 84 · function

```
to_bytes(self)
```

AST · строки 84–87

```
85 Операция — ''' Returns current XML data as bytes '''
86 Вызывает ET.register_namespace('', "http://www.epicgames.com/BuildGraph")
87 Возвращает ET.tostring(self._root, encoding='utf-8', xml_declaration=True) if self.is_valid() else None
```

<a id="sym-2113585"></a>

## save

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 89 · function

```
save(self, path)
```

AST · строки 89–92

```
90 Операция — ''' Saves current XML data to file '''
91 Если self.is_valid()
92   Вызывает self._tree.write(path, encoding="utf-8", xml_declaration=True)
```

<a id="sym-2113586"></a>

## is_valid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 94 · function

```
is_valid(self)
```

AST · строки 94–96

```
95 Операция — ''' Checks if XML was successfully loaded, and contains valid data '''
96 Возвращает self._tree is not None and self._root is not None
```

<a id="sym-2113587"></a>

## _resolve_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 98 · function

```
_resolve_path(self, source)
```

AST · строки 98–101

```
99 Операция — ''' Resolves placeholders in paths from XML '''
100 Записывает в output значение re.sub(r"\$\((.*?)\)", lambda m: self._properties.get(m.group(1), m.group(0)), source)
101 Возвращает os.path.normpath(output)
```

<a id="sym-2113588"></a>

## _get_property

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 103 · function

```
_get_property(self, property_name)
```

AST · строки 103–105

```
104 Операция — ''' Returns value of a specified XML property '''
105 Возвращает self._properties.get(property_name, "") if self.is_valid() else None
```

<a id="sym-2113589"></a>

## get_test_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 107 · function

```
get_test_path(self)
```

AST · строки 107–109

```
108 Операция — ''' Returns original test file path '''
109 Возвращает self._file_path
```

<a id="sym-2113590"></a>

## get_ndisplay_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 111 · function

```
get_ndisplay_config_path(self)
```

AST · строки 111–121

```
112 Операция — ''' Returns nDisplay config paths specified in an XML test '''
115 Записывает в config_path значение self._get_property("DisplayConfigPath")
118 Если config_path
119   Записывает в config_path значение self._resolve_path(config_path)
121 Возвращает config_path
```

<a id="sym-2113591"></a>

## get_test_map

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 123 · function

```
get_test_map(self)
```

AST · строки 123–125

```
124 Операция — ''' Returns test map if specified '''
125 Возвращает self._get_property("MapOverride")
```

<a id="sym-2113592"></a>

## get_script_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/ndisplayTest.py, строка 127 · function

```
get_script_dir(self)
```

AST · строки 127–129

```
128 Операция — ''' Returns script dir if specified '''
129 Возвращает self._get_property("ICVFXScriptDir")
```

<a id="sym-2113593"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 32 · function

```
__init__(self, existing_devices, parent=None)
```

AST · строки 32–54

```
35 Записывает в self.baseInitializing значение True
37 Вызывает super().__init__( device_type="nDisplayTest", existing_devices=existing_devices, parent=parent)
43 Записывает в self.baseInitializing значение False
46 Записывает в self.existing_devices значение existing_devices
47 Записывает в self.test_dir значение self.get_default_test_dir()
48 Вызывает LOGGER.info(f"Test location: '{self.test_dir}'")
51 Вызывает self.initialize_widgets()
54 Вызывает self.refresh_validity()
```

<a id="sym-2113594"></a>

## initialize_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 57 · function

```
initialize_widgets(self)
```

AST · строки 57–123

```
58 Операция — ''' Performs widgets initialization '''
61 Вызывает self.setMinimumWidth(640)
64 Вызывает self.form_layout.removeRow(self.name_field)
65 Вызывает self.form_layout.removeRow(self.address_field)
66 Записывает в self.name_field значение None
67 Записывает в self.address_field значение None
70 Записывает в grid_layout значение QtWidgets.QGridLayout()
73 Записывает в lblTestDir значение QtWidgets.QLabel(self, text="Tests Location")
76 Записывает в self.txtTestDir значение QtWidgets.QLineEdit()
77 Вызывает self.txtTestDir.setReadOnly(False)
78 Вызывает self.txtTestDir.setText(self.test_dir)
79 Вызывает self.txtTestDir.textChanged.connect(lambda text: self.set_test_location(str(text).strip(' "'), False))
82 Записывает в self.btnBrowseTestDir значение QtWidgets.QPushButton(self, text="Browse")
83 Вызывает self.btnBrowseTestDir.clicked.connect(self.on_clicked_btnBrowseTestDir)
86 Записывает в test_dir_layout значение QtWidgets.QHBoxLayout()
87 Вызывает test_dir_layout.addWidget(self.txtTestDir)
88 Вызывает test_dir_layout.addWidget(self.btnBrowseTestDir)
91 Записывает в lblTestFile значение QtWidgets.QLabel(self, text="Test File")
94 Записывает в self.cbTests значение sb_widgets.SearchableComboBox(self)
95 Вызывает self.cbTests.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Preferred)
96 Вызывает self.cbTests.setEditable(False)
99 Записывает в test_file_layout значение QtWidgets.QHBoxLayout()
100 Вызывает test_file_layout.addWidget(self.cbTests)
103 Вызывает grid_layout.addWidget(lblTestDir, 0, 0)
104 Вызывает grid_layout.addLayout(test_dir_layout, 0, 1)
105 Вызывает grid_layout.addWidget(lblTestFile, 1, 0)
106 Вызывает grid_layout.addLayout(test_file_layout, 1, 1)
109 Вызывает self.form_layout.addRow(grid_layout)
112 Записывает в spacer_layout значение QtWidgets.QHBoxLayout()
113 Вызывает spacer_layout.addItem( QtWidgets.QSpacerItem(20, 20, QtWidgets.QSizePolicy.Minimum, QtWidgets.QSizePolicy.Expanding))
115 Вызывает self.form_layout.addRow("", spacer_layout)
118 Если self.existing_devices
119   Вызывает self.layout().addWidget( QtWidgets.QLabel("Warning! All existing nDisplay devices will be replaced."))
123 Вызывает self.refresh_test_list()
```

<a id="sym-2113595"></a>

## set_test_location

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 125 · function

```
set_test_location(self, test_location, update_editbox = True)
```

AST · строки 125–131

```
126 Операция — ''' Sets new test location and re-scans for available tests '''
127 Вызывает LOGGER.info(f"Set new test location: {test_location}")
128 Записывает в self.test_dir значение test_location
129 Если update_editbox
130   Вызывает self.txtTestDir.setText(self.test_dir)
131 Вызывает self.refresh_test_list()
```

<a id="sym-2113596"></a>

## refresh_test_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 133 · function

```
refresh_test_list(self)
```

AST · строки 133–144

```
134 Операция — ''' Parses the currently selected test directory for all available test files (xml)'''
137 Вызывает self.cbTests.clear()
140 Записывает в test_files значение glob.glob(f"{self.test_dir}/*.xml")
141 Записывает в test_file_names значение [os.path.splitext(os.path.basename(file))[0] for file in test_files]
144 Вызывает self.cbTests.addItems(test_file_names)
```

<a id="sym-2113597"></a>

## get_default_test_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 146 · function

```
get_default_test_dir(self)
```

AST · строки 146–157

```
147 Операция — ''' Returns default test location '''
150 Записывает в project_dir значение CONFIG.get_project_dir()
151 Записывает в build_dir значение os.path.join(project_dir, "Build")
152 Записывает в automation_dir значение os.path.join(build_dir, "Automation")
155 Записывает в result_dir значение next((p for p in [automation_dir, build_dir] if os.path.exists(p)), project_dir)
157 Возвращает result_dir
```

<a id="sym-2113598"></a>

## on_clicked_btnBrowseTestDir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 159 · function

```
on_clicked_btnBrowseTestDir(self)
```

AST · строки 159–173

```
160 Операция — ''' Opens a folder dialog to browse for the test directory '''
163 Записывает в dir_old значение self.test_dir
164 Записывает в dir_new значение QtWidgets.QFileDialog.getExistingDirectory(self, "Choose tests location", self.test_dir)
167 Если os.path.exists(dir_new)
168   Записывает в dir_new значение os.path.normpath(dir_new)
169   Если dir_old != dir_new
170     Вызывает self.set_test_location(dir_new)
173 Вызывает self.refresh_validity()
```

<a id="sym-2113599"></a>

## get_selected_test_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 175 · function

```
get_selected_test_file(self)
```

AST · строки 175–178

```
176 Операция — ''' Returns the test chosen '''
177 Записывает в test_name значение self.cbTests.currentText()
178 Возвращает os.path.join(self.test_dir, test_name + ".xml")
```

<a id="sym-2113600"></a>

## devices_to_add

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 180 · function

```
devices_to_add(self)
```

AST · строки 180–223

```
181 Операция — ''' [override] Provides a list of devices to add '''
184 Записывает в test_path значение self.get_selected_test_file()
185 Если not test_path
186   Вызывает LOGGER.error(f"Wrong test path: {test_path}")
187   Возвращает []
190 Записывает в test_chosen значение nDisplayTest.parse_test(test_path)
191 Если not test_chosen
192   Вызывает LOGGER.error(f"Couldn't parse test file: {test_path}")
193   Возвращает []
196 Записывает в config_path значение test_chosen.get_ndisplay_config_path()
197 Если not config_path
198   Вызывает LOGGER.error(f"No nDisplay configuration file found in test: {test_path}")
199   Возвращает []
202 Вызывает DevicenDisplay.csettings['ndisplay_config_file'].update_value(config_path)
203 Вызывает DevicenDisplay.csettings['launch_mode'].update_value(LaunchMode.Standalone.value)
204 Вызывает DevicenDisplayTest.tsettings['ndisplay_test_file'].update_value(test_path)
205 Записывает в DevicenDisplayTest.current_test значение test_chosen
208 Защищённый блок — try
209   Записывает в devices значение DevicenDisplay.parse_config(os.path.normpath(config_path)).nodes
210   Если len(devices) == 0
211     Вызывает LOGGER.error(f"Could not read any devices in nDisplay config: {config_path}")
214   Цикл — for node in devices
215     Если node['primary']
216       Вызывает DevicenDisplay.csettings['primary_device_name'].update_value(node['name'])
217       Выходит из ближайшего цикла или switch — break
219   Возвращает devices
221   Обработчик исключения — except (IndexError, KeyError, FileNotFoundError)
222     Вызывает LOGGER.error(f"Error parsing nDisplay config: {config_path}")
223     Возвращает []
```

<a id="sym-2113601"></a>

## devices_to_remove

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 225 · function

```
devices_to_remove(self)
```

AST · строки 225–228

```
226 Операция — ''' [override] Provides a list of devices to remove '''
228 Возвращает self.existing_devices
```

<a id="sym-2113602"></a>

## refresh_validity

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 230 · function

```
refresh_validity(self)
```

AST · строки 230–238

```
231 Операция — ''' [override] Updates the Ok button state '''
234 Если self.baseInitializing
235   Завершает вызов без значения
238 Вызывает self.ok_btn.setEnabled(bool(self.cbTests.currentText().strip()))
```

<a id="sym-2113603"></a>

## populate_context_menu

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 248 · function

```
populate_context_menu(self, cmenu: QtWidgets.QMenu)
```

AST · строки 248–253

```
249 Операция — ''' [override] Called to populate the given context menu with any desired actions '''
250 Вызывает cmenu.addAction("Open fetched log", lambda: self.signal_open_last_log.emit(self))
251 Вызывает cmenu.addAction("Open fetched trace", lambda: self.signal_open_last_trace.emit(self))
252 Вызывает cmenu.addAction("Show artifacts", lambda: self.signal_open_test_artifacts.emit(self))
253 Вызывает cmenu.addAction("Copy last launch command", lambda: self.signal_copy_last_launch_command.emit(self))
```

<a id="sym-2113604"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 329 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 329–343

```
330 Вызывает super().__init__(name, address, **kwargs)
333 Записывает в self.unreal_client.delegates['send file complete'] значение self.on_send_file_complete
336 Вызывает self.reset_launch_temporary_data()
339 Если (self.current_test is None)
340   Записывает в test_file значение self.tsettings['ndisplay_test_file'].get_value()
341   Записывает в self.current_test значение nDisplayTest.parse_test(test_file)
342   Если self.current_test is None
343     Вызывает LOGGER.error(f'Could not initialzie test data. Something is wrong with test file: "{test_file}"')
```

<a id="sym-2113605"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 346 · function

```
plugin_settings(cls)
```

AST · строки 346–356

```
347 Операция — ''' Returns common settings that belong to all devices of this class. '''
348 Возвращает [ cls.tsettings['ndisplay_test_file'], cls.tsettings['game_target_override'], cls.tsettings['editor_target_override'], cls.tsettings['test_build_info'], cls.tsettings['test_multi_node_delay'], cls.tsettings['test_run_boot_editor'], cls.tsettings['report_24fps_format'], ] + DevicenDisplay.plugin_settings()
```

<a id="sym-2113606"></a>

## test_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 359 · function

```
test_name(self)
```

AST · строки 359–363

```
360 Операция — ''' Returns current test name '''
361 Записывает в file_path значение self.tsettings['ndisplay_test_file'].get_value()
362 Записывает в file_name значение os.path.splitext(os.path.basename(file_path))[0]
363 Возвращает file_name
```

<a id="sym-2113607"></a>

## reset_launch_temporary_data

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 365 · function

```
reset_launch_temporary_data(self)
```

AST · строки 365–370

```
366 Операция — ''' Cleans up the temporary data used to launch a test '''
367 Записывает в self.is_sending_cfg_file значение False
368 Записывает в self.remote_path_cfg значение None
369 Записывает в self.is_sending_test_file значение False
370 Записывает в self.remote_path_test значение None
```

<a id="sym-2113608"></a>

## device_widget_registered

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 372 · function

```
device_widget_registered(self, device_widget)
```

AST · строки 372–377

```
373 Операция — '''[override]  Device interface method '''
375 Вызывает super().device_widget_registered(device_widget)
377 Вызывает device_widget.signal_open_test_artifacts.connect(self.on_open_test_artifacts)
```

<a id="sym-2113609"></a>

## on_open_test_artifacts

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 379 · function

```
on_open_test_artifacts(self)
```

AST · строки 379–384

```
380 Операция — ''' Opens test artifacts location in a browser '''
381 Если self.artifacts_dir and self.artifacts_dir.exists()
382   Вызывает os.startfile(self.artifacts_dir)
383 Иначе
384   Вызывает LOGGER.warning('Output directory not found.')
```

<a id="sym-2113610"></a>

## get_connected_devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 386 · function

```
get_connected_devices(self)
```

AST · строки 386–395

```
387 Операция — ''' Returns a list with the connected devices/nodes '''
390 Записывает в nodes значение []
391 Цикл — for device in self.active_unreal_devices
392   Записывает в is_device_connected значение (device.status == DeviceStatus.CLOSED) or (device.status == DeviceStatus.OPEN)
393   Если (device.device_type == "nDisplayTest") and is_device_connected
394     Вызывает nodes.append(device)
395 Возвращает nodes
```

<a id="sym-2113611"></a>

## on_send_file_complete

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 397 · function

```
on_send_file_complete(self, message)
```

AST · строки 397–440

```
398 Операция — ''' Handles file transition finish callback '''
401 Защищённый блок — try
402   Записывает в destination значение message['destination']
403   Записывает в succeeded значение message['bAck']
404   Записывает в error значение message.get('error')
405   Обработчик исключения — except KeyError
406     Вызывает LOGGER.error(f'Error parsing "send file complete" response ({message})')
407     Завершает вызов без значения
410 Записывает в ext значение os.path.splitext(destination)[1].lower()
412 Если (ext == '.ndisplay') and self.is_sending_cfg_file
414   Записывает в self.is_sending_cfg_file значение False
415   Записывает в self.remote_path_cfg значение destination
417   Если succeeded
418     Вызывает LOGGER.info(f"{self.name}: nDisplay config successfully transferred to {destination}")
419   Иначе
420     Вызывает LOGGER.error(f"{self.name}: nDisplay config transfer failed: {error}")
423   Вызывает self.generate_and_deploy_test_script()
425 Иначе, если (ext == '.xml') and self.is_sending_test_file
427   Записывает в self.is_sending_test_file значение False
428   Записывает в self.remote_path_test значение destination
430   Если succeeded
431     Вызывает LOGGER.info(f"{self.name}: nDisplay test file successfully transferred to {destination}")
432   Иначе
433     Вызывает LOGGER.error(f"{self.name}: nDisplay test file transfer failed: {error}")
436   Вызывает self.launch_test()
438 Иначе
439   Вызывает LOGGER.error(f"{self.name}: Unexpected send file completion for {destination}")
440   Завершает вызов без значения
```

<a id="sym-2113612"></a>

## generate_and_deploy_config_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 442 · function

```
generate_and_deploy_config_file(self)
```

AST · строки 442–467

```
443 Операция — ''' Generates temp config with local overrides '''
446 Записывает в cfg_file значение self.current_test.get_ndisplay_config_path()
448 Записывает в cfg_ext значение os.path.splitext(cfg_file)[1].lower()
451 Если cfg_ext == '.uasset'
452   Записывает в cfg_content значение self.__class__.extract_configexport_from_uasset(cfg_file).encode('utf-8')
453 Иначе
454   В контексте — with open(cfg_file, 'rb') as f
455     Записывает в cfg_content значение f.read()
458 Записывает в cfg_ext значение ".ndisplay"
459 Записывает в cfg_content значение self.__class__.apply_local_overrides_to_config(cfg_content, cfg_ext).encode('utf-8')
462 Записывает в remote_path_cfg_requested значение f'%TEMP%/ndisplay/{self.name}_{uuid.uuid4().hex[:12]}{cfg_ext}'
465 Записывает в self.is_sending_cfg_file значение True
466 Записывает в _, cfg_msg значение message_protocol.create_send_filecontent_message(cfg_content, remote_path_cfg_requested)
467 Вызывает self.unreal_client.send_message(cfg_msg)
```

<a id="sym-2113613"></a>

## generate_and_deploy_test_script

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 469 · function

```
generate_and_deploy_test_script(self)
```

AST · строки 469–500

```
470 Операция — ''' Generate new test files with updated config path, and deploys it to a test machine '''
473 Если not self.remote_path_cfg
474   Вызывает LOGGER.error(f"No remote config path available for {self.name}")
475   Завершает вызов без значения
478 Записывает в test_ext значение ".xml"
479 Записывает в remote_path_test_requested значение f'%TEMP%/ndisplay/{self.name}_{uuid.uuid4().hex[:12]}{test_ext}'
481 Защищённый блок — try: # Duplicate our test data
483   Записывает в test_cloned значение self.current_test.duplicate()
486   Вызывает test_cloned.update_properties({ "DisplayConfigPath": f"{self.remote_path_cfg}" })
491   Записывает в test_content значение test_cloned.to_bytes()
494   Записывает в self.is_sending_test_file значение True
495   Записывает в _, test_msg значение message_protocol.create_send_filecontent_message(test_content, remote_path_test_requested)
496   Вызывает self.unreal_client.send_message(test_msg)
498   Обработчик исключения — except Exception as e
499     Вызывает LOGGER.error(f"Could not deploy test file for {self.name}: {e}")
500     Завершает вызов без значения
```

<a id="sym-2113614"></a>

## prepare_location_for_artifacts

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 502 · function

```
prepare_location_for_artifacts(self)
```

AST · строки 502–515

```
503 Операция — ''' Generates the name of output directory, and creates it '''
505 Защищённый блок — try: # Create directory with the generated name
507   Записывает в formatted_test_time значение datetime.now().strftime("%d%m%y_%I%M%S")
508   Записывает в download_dir значение self.get_log_download_dir()
509   Записывает в download_dir значение Path(download_dir) / self.test_name / formatted_test_time
510   Вызывает Path(download_dir).mkdir(parents=True, exist_ok=True)
511   Записывает в DevicenDisplayTest.artifacts_dir значение Path(download_dir)
512   Обработчик исключения — except
513     Записывает в DevicenDisplayTest.artifacts_dir значение self.get_log_download_dir()
515 Вызывает LOGGER.info(f'Test output dir: {str(DevicenDisplayTest.artifacts_dir)}')
```

<a id="sym-2113615"></a>

## pre_launch_delay

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 517 · function

```
pre_launch_delay(self)
```

AST · строки 517–534

```
518 Операция — ''' Performs conditional delay before launch '''
521 В контексте — with DevicenDisplayTest.addr_run_tracking_lock: # If any node has already started on this host
523   Если self.address in DevicenDisplayTest.addr_run_tracking
525     Записывает в time_delta значение datetime.now() - DevicenDisplayTest.addr_run_tracking[self.address]
526     Записывает в launch_delay значение self.tsettings['test_multi_node_delay'].get_value()
528     Если (time_delta.seconds < launch_delay)
529       Записывает в sleep_time значение launch_delay - time_delta.seconds
530       Вызывает LOGGER.info(f'Pre-launch delay: {sleep_time} seconds')
531       Вызывает time.sleep(sleep_time)
534   Записывает в DevicenDisplayTest.addr_run_tracking[self.address] значение datetime.now()
```

<a id="sym-2113616"></a>

## pre_launch_check

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 536 · function

```
bool pre_launch_check(self)
```

AST · строки 536–564

```
537 Операция — ''' Checks if everything is Ok before launch '''
540 Если self.current_test is None
541   Вызывает LOGGER.error("No test data loaded")
542   Возвращает False
545 Записывает в test_file значение self.current_test.get_test_path()
546 Если not os.path.exists(test_file)
547   Вызывает LOGGER.error("Test file not found")
548   Возвращает False
551 Записывает в nodes значение self.get_connected_devices()
552 Записывает в nodes_num значение len(nodes)
553 Если nodes_num < 1
554   Вызывает LOGGER.error(f"Invalid node count {nodes_num}")
555   Возвращает False
558 Записывает в primary_name значение DevicenDisplay.csettings['primary_device_name'].get_value()
559 Если not any(node.name == primary_name for node in nodes)
560   Вызывает LOGGER.error("Primary node not found")
561   Возвращает False
564 Возвращает True
```

<a id="sym-2113617"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 566 · function

```
launch(self, map_name)
```

AST · строки 566–594

```
567 Операция — ''' [override] Starts an instance of device '''
570 Вызывает self.pre_launch_delay()
573 Записывает в self.last_launch_time значение datetime.now()
576 Если not self.pre_launch_check()
577   Вызывает LOGGER.error("Pre-launch check failed")
578   Вызывает self.widget._close()
579   Завершает вызов без значения
581 Вызывает LOGGER.info(f"Starting: {self.current_test.get_test_path()}")
584 Если self.is_primary()
585   Вызывает self.prepare_location_for_artifacts()
586   Вызывает self.rsync_server.set_incoming_logs_path(DevicenDisplayTest.artifacts_dir)
588 Защищённый блок — try: # Test launch is a multi-step procedure that starts from config deployment
590   Вызывает self.generate_and_deploy_config_file()
591   Обработчик исключения — except Exception as e
592     Вызывает print(f"Couldn't start test: {e}")
593     Вызывает self.widget._close()
594     Завершает вызов без значения
```

<a id="sym-2113618"></a>

## launch_test

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 596 · function

```
launch_test(self)
```

AST · строки 596–646

```
597 Операция — ''' Starts the test on the destination machine '''
600 Записывает в runuat значение os.path.join(str(Path(CONFIG.ENGINE_DIR.get_value()).parent), "RunUAT.bat")
601 Записывает в project_name значение CONFIG.PROJECT_NAME.get_value()
602 Записывает в program_name значение UnrealJobs.Unreal.value
603 Записывает в script_dir значение "Engine/Plugins/VirtualProduction/ICVFXTesting/Build"
606 Записывает в param_executable значение 'cmd'
607 Записывает в param_extra значение self.generate_extra_cmdline_params()
608 Записывает в param_args значение '/C call ' + \ f'{runuat} ' + \ 'BuildGraph ' + \ f'-Script=\"{self.remote_path_test}\" ' + \ f'-Target=\"BuildAndTest {project_name}\" ' + \ f'-ScriptDir=\"{script_dir}\" ' + \ f'{param_extra}'
617 Вызывает self.last_launch_command.update_value(f'{param_executable} {param_args}')
620 Вызывает self.reset_launch_temporary_data()
623 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path = param_executable, prog_args = param_args, prog_name = program_name, caller = self.name, update_clients_with_stdout = False, priority_modifier = sb_utils.PriorityModifier.Normal.value, lock_gpu_clock = False, )
634 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
645 Если DevicenDisplay.csettings['minimize_before_launch'].get_value(True)
646   Вызывает self.minimize_windows()
```

<a id="sym-2113619"></a>

## generate_extra_cmdline_params

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 648 · function

```
generate_extra_cmdline_params(self)
```

AST · строки 648–716

```
649 Операция — ''' Generates additional cmdline parameters for the test session '''
652 Записывает в bool_str значение lambda b: "true" if b else "false"
654 Записывает в cl_str значение lambda cl: str(cl) if cl else "na"
657 Записывает в project_name значение CONFIG.PROJECT_NAME.get_value()
658 Записывает в project_path значение CONFIG.get_project_dir()
659 Записывает в with_trace значение True if CONFIG.INSIGHTS_TRACE_ENABLE.get_value() else False
660 Записывает в trace_file значение self.generate_trace_file_name()
661 Записывает в wnd_pos значение self.settings['window_position'].get_value()
662 Записывает в wnd_res значение self.settings['window_resolution'].get_value()
663 Записывает в fullscreen значение self.settings['fullscreen'].get_value()
664 Записывает в headless значение self.settings['headless'].get_value()
665 Записывает в run_editor_boot_test значение self.tsettings['test_run_boot_editor'].get_value()
666 Записывает в max_gpu_count значение DevicenDisplay.csettings["max_gpu_count"].get_value(self.name)
669 Обновляет extra_args операцией = \ с f'-set:ProjectName={project_name} ' + \ f'-set:ProjectPath="{project_path}" ' + \ f'-set:IsOnStagePerfTest={bool_str(True)} ' + \ f'-set:SkipPerfReportServer={bool_str(True)} ' + \ f'-set:EditorBootTest={bool_str(run_editor_boot_test)} ' + \ f'-set:TestNameExt={self.test_name} ' + \ f'-set:WithTrace={bool_str(with_trace)} ' + \ f'-set:TraceFileName={trace_file} ' + \ f'-set:DisplayClusterNodeName={self.name} ' + \ f'-set:Fullscreen={bool_str(fullscreen)} ' + \ f'-set:Offscreen={bool_str(headless)} ' + \ f'-set:WndLocX={wnd_pos[0]} ' + \ f'-set:WndLocY={wnd_pos[1]} ' + \ f'-set:WndResX={wnd_res[0]} ' + \ f'-set:WndResY={wnd_res[1]} ' + \ f'-set:MaxGPUCount={max_gpu_count} '
688 Записывает в target_game значение self.tsettings['game_target_override'].get_value()
689 Если target_game
690   Обновляет extra_args операцией += с f'-set:TargetName={target_game} '
693 Записывает в target_edtr значение self.tsettings['editor_target_override'].get_value()
694 Если target_edtr
695   Обновляет extra_args операцией += с f'-set:EditorTargetName={target_edtr} '
698 Записывает в level значение CONFIG.CURRENT_LEVEL
699 Если map_name_is_valid(level)
700   Обновляет extra_args операцией += с f'-set:MapOverride={level} '
703 Записывает в use_24fps_report значение self.tsettings['report_24fps_format'].get_value()
704 Если use_24fps_report
705   Обновляет extra_args операцией += с f'-set:SummaryReportType=VP24fps '
708 Записывает в build_info значение self.tsettings['test_build_info'].get_value()
709 Если build_info
711   Обновляет extra_args операцией += с f'-set:TestBuildName={build_info} '
712 Иначе
714   Обновляет extra_args операцией += с f'-set:TestBuildName=E:{cl_str(self.engine_changelist)}-P:{cl_str(self.project_changelist)} '
716 Возвращает extra_args
```

<a id="sym-2113620"></a>

## generate_extra_cmdline_params::bool_str

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 652 · function

```
generate_extra_cmdline_params::bool_str(b)
```

Лямбда Python · строки 652–652

```
652 При вызове возвращает результат выражения 'true' if b else 'false'
```

<a id="sym-2113621"></a>

## generate_extra_cmdline_params::cl_str

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 654 · function

```
generate_extra_cmdline_params::cl_str(cl)
```

Лямбда Python · строки 654–654

```
654 При вызове возвращает результат выражения str(cl) if cl else 'na'
```

<a id="sym-2113622"></a>

## generate_trace_file_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 718 · function

```
generate_trace_file_name(self)
```

AST · строки 718–720

```
719 Операция — ''' Generates the name of a trace file for this device. '''
720 Возвращает f'{self.name}_{self.last_launch_time.strftime("%d%m%y_%I%M%S")}.utrace'
```

<a id="sym-2113623"></a>

## generate_remote_test_root_directory

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 722 · function

```
generate_remote_test_root_directory(self)
```

AST · строки 722–734

```
723 Операция — ''' Generates remote test root directory path. '''
725 Записывает в prj_name значение CONFIG.PROJECT_NAME.get_value(self.name)
727 Записывает в root_dir значение Path(CONFIG.ENGINE_DIR.get_value(self.name)).parent
728 Записывает в root_dir значение root_dir / 'LocalBuilds/Reports'
729 Записывает в root_dir значение root_dir / prj_name
730 Записывает в root_dir значение root_dir / self.test_name
731 Записывает в root_dir значение root_dir / self.name
732 Записывает в root_dir значение root_dir / f'{prj_name}Win64{prj_name}Perf'
734 Возвращает root_dir
```

<a id="sym-2113624"></a>

## generate_remote_test_log_filepath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 736 · function

```
generate_remote_test_log_filepath(self)
```

AST · строки 736–741

```
737 Операция — ''' Generates remote test log file path. '''
738 Записывает в remote_file значение self.generate_remote_test_root_directory()
739 Записывает в remote_file значение remote_file / 'ICVFXTest.PerformanceReport_(Win64_Development_EditorGame)'
740 Записывает в remote_file значение remote_file / 'EditorGame/EditorGameOutput.log'
741 Возвращает remote_file
```

<a id="sym-2113625"></a>

## generate_remote_test_utrace_filepath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 743 · function

```
generate_remote_test_utrace_filepath(self)
```

AST · строки 743–747

```
744 Операция — ''' Generates remote test utrace file path. '''
745 Записывает в remote_file значение self.generate_remote_test_root_directory()
746 Записывает в remote_file значение remote_file / self.generate_trace_file_name()
747 Возвращает remote_file
```

<a id="sym-2113626"></a>

## generate_remote_test_report_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 749 · function

```
generate_remote_test_report_dir(self)
```

AST · строки 749–753

```
750 Операция — ''' Generates remote test report directory path. '''
751 Записывает в report_dir значение self.generate_remote_test_root_directory()
752 Записывает в report_dir значение report_dir / 'ICVFXTest.PerformanceReport_(Win64_Development_EditorGame)/Reports/Performance'
753 Возвращает report_dir
```

<a id="sym-2113627"></a>

## do_program_ended_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 755 · function

```
do_program_ended_update(self, *, program_name: str, returncode: int, get_stdout_str: Callable[[], str], get_stderr_str: Callable[[], str], )
```

AST · строки 755–776

```
761 Операция — ''' [override] Handles test & transfer finish '''
764 В контексте — with DevicenDisplayTest.addr_run_tracking_lock
765   Вызывает DevicenDisplayTest.addr_run_tracking.clear()
768 Вызывает super().do_program_ended_update( program_name=program_name, returncode=returncode, get_stdout_str=get_stdout_str, get_stderr_str=get_stderr_str)
775 Если program_name == UnrealJobs.Unreal.value
776   Вызывает self.start_retrieve_report(unreal_exit_code=returncode)
```

<a id="sym-2113628"></a>

## start_retrieve_log

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 778 · function

```
start_retrieve_log(self, unreal_exit_code: int)
```

AST · строки 778–787

```
779 Операция — ''' [override] Retrieve the log file if logging is enabled. '''
782 Записывает в local_log_path значение DevicenDisplayTest.artifacts_dir / self.log_filename
783 Записывает в remote_log_path значение self.generate_remote_test_log_filepath()
785 Вызывает self.last_log_path.update_value(str(local_log_path))
787 Возвращает self.fetch_file(remote_log_path, self.log_filename)
```

<a id="sym-2113629"></a>

## start_retrieve_utrace

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 789 · function

```
start_retrieve_utrace(self, unreal_exit_code:int )
```

AST · строки 789–802

```
790 Операция — ''' [override] Retrieve the utrace file if tracing is enabled. '''
792 Если not CONFIG.INSIGHTS_TRACE_ENABLE.get_value()
793   Возвращает False
796 Записывает в local_utrace_filename значение f'{self.name}.utrace'
797 Записывает в local_utrace_path значение DevicenDisplayTest.artifacts_dir / local_utrace_filename
798 Записывает в remote_utrace_path значение self.generate_remote_test_utrace_filepath()
800 Вызывает self.last_trace_path.update_value(str(local_utrace_path))
802 Возвращает self.fetch_file(remote_utrace_path, local_utrace_filename)
```

<a id="sym-2113630"></a>

## start_retrieve_report

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/ndisplayTest/plugin_ndisplayTest.py, строка 804 · function

```
start_retrieve_report(self, unreal_exit_code:int )
```

AST · строки 804–817

```
805 Операция — ''' Retrieve report files. '''
808 Записывает в reports значение [ 'HistoricReport_14DaysBase.html', 'HistoricReport_AllTimeBase.html', 'SummaryTable.html' ]
815 Записывает в remote_report_dir значение self.generate_remote_test_report_dir()
816 Цикл — for report in reports
817   Вызывает self.fetch_file(Path(remote_report_dir) / report, f'{self.name}_{report}')
```

<a id="sym-2113631"></a>

## unresponsive_shogun

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 15 · function

```
unresponsive_shogun(f)
```

AST · строки 15–33

```
16 Операция — """
    Decorator to gracefully disconnect if a Shogun command comes back with
    vicon_core_api.client.RPCError.
    """
20 Операция — @wraps(f) def wrapped(self, *args, **kwargs): try: return f(self, *args, **kwargs) except vicon_core_api.client.RPCError: self.device_qt_handler.signal_device_connect_failed.emit(self) return None except ModuleNotFoundError: LOGGER.error( 'Could not connect to Shogun because the module was not ' 'installed') return None
33 Возвращает wrapped
```

<a id="sym-2113632"></a>

## unresponsive_shogun::wrapped

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 21 · function

```
unresponsive_shogun::wrapped(self, *args, **kwargs)
```

AST · строки 21–31

```
22 Защищённый блок — try
23   Возвращает f(self, *args, **kwargs)
24   Обработчик исключения — except vicon_core_api.client.RPCError
25     Вызывает self.device_qt_handler.signal_device_connect_failed.emit(self)
26     Возвращает None
27   Обработчик исключения — except ModuleNotFoundError
28     Вызывает LOGGER.error( 'Could not connect to Shogun because the module was not ' 'installed')
31     Возвращает None
```

<a id="sym-2113633"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 37 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 37–47

```
38 Записывает в self.setting_save_path значение StringSetting("save_path", "Save Path", "")
39 Вызывает super().__init__(name, address, **kwargs)
41 Записывает в self.trigger_start значение True
42 Записывает в self.trigger_stop значение True
44 Записывает в self.client значение None
46 Записывает в self._slate значение 'slate'
47 Записывает в self._take значение 1
```

<a id="sym-2113634"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 49 · function

```
device_settings(self)
```

AST · строки 49–50

```
50 Возвращает super().device_settings() + [self.setting_save_path]
```

<a id="sym-2113635"></a>

## save_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 53 · function

```
save_path(self)
```

AST · строки 53–54

```
54 Возвращает self.setting_save_path.get_value()
```

<a id="sym-2113636"></a>

## save_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 58 · function

```
save_path(self, value)
```

AST · строки 58–64

```
59 Если self.setting_save_path.get_value() == value
60   Завершает вызов без значения
62 Вызывает self.setting_save_path.update_value(value)
64 Вызывает self.set_capture_folder()
```

<a id="sym-2113637"></a>

## connect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 67 · function

```
connect_listener(self)
```

AST · строки 67–77

```
68 Вызывает super().connect_listener()
70 Записывает в self.client значение vicon_core_api.Client(self.address)
71 Записывает в self.capture_service значение shogun_live_api.CaptureServices(self.client)
73 Если self.client.connected
74   Записывает в self.status значение DeviceStatus.READY
75   Вызывает self.set_capture_folder()
76 Иначе
77   Вызывает self.device_qt_handler.signal_device_connect_failed.emit(self)
```

<a id="sym-2113638"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 80 · function

```
set_slate(self, value)
```

AST · строки 80–83

```
81 Записывает в self._slate значение value
82 Вызывает self.capture_service.set_capture_name( utils.capture_name(self._slate, self._take))
```

<a id="sym-2113639"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 86 · function

```
set_take(self, value)
```

AST · строки 86–89

```
87 Записывает в self._take значение value
88 Вызывает self.capture_service.set_capture_name( utils.capture_name(self._slate, self._take))
```

<a id="sym-2113640"></a>

## set_capture_folder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 92 · function

```
set_capture_folder(self)
```

AST · строки 92–105

```
93 Записывает в d значение datetime.date.today()
95 Записывает в save_path значение d.strftime(self.save_path)
100 Записывает в result значение self.capture_service.set_capture_folder(save_path)
102 Если result != vicon_core_api.result.Result.Ok
103   Вызывает LOGGER.error( f'{self.name}: "{save_path}" is an invalid path. ' 'Capture Folder not set')
```

<a id="sym-2113641"></a>

## record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 108 · function

```
record_start(self, slate, take, description)
```

AST · строки 108–118

```
109 Если self.is_disconnected or not self.trigger_start
110   Завершает вызов без значения
112 Вызывает self.set_slate(slate)
113 Вызывает self.set_take(take)
115 Записывает в result, _ значение self.capture_service.start_capture()
117 Если result == vicon_core_api.result.Result.Ok
118   Вызывает self.record_start_confirm(self.timecode())
```

<a id="sym-2113642"></a>

## record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 121 · function

```
record_stop(self)
```

AST · строки 121–135

```
122 Если self.is_disconnected or not self.trigger_stop
123   Завершает вызов без значения
125 Записывает в result значение self.capture_service.stop_capture(0)
127 Операция — import time
128 Вызывает time.sleep(3)
130 Если result == vicon_core_api.result.Result.Ok
132   Записывает в result, _, _ значение self.capture_service.latest_capture_file_paths()
135   Вызывает self.record_stop_confirm(self.timecode(), paths=None)
```

<a id="sym-2113643"></a>

## timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 137 · function

```
timecode(self)
```

AST · строки 137–138

```
138 Возвращает '00:00:00:00'
```

<a id="sym-2113644"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 142 · function

```
__init__(self, name, device_hash, address, icons, parent=None)
```

AST · строки 142–143

```
143 Вызывает super().__init__(name, device_hash, address, icons, parent=parent)
```

<a id="sym-2113645"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 145 · function

```
_add_control_buttons(self)
```

AST · строки 145–182

```
146 Вызывает super()._add_control_buttons()
147 Записывает в self.trigger_start_button значение self.add_control_button( ':/icons/images/icon_trigger_start_disabled.png', icon_hover=':/icons/images/icon_trigger_start_hover.png', icon_disabled=':/icons/images/icon_trigger_start_disabled.png', icon_on=':/icons/images/icon_trigger_start.png', icon_hover_on=':/icons/images/icon_trigger_start_hover.png', icon_disabled_on=':/icons/images/icon_trigger_start_disabled.png', tool_tip='Trigger when recording starts', checkable=True, checked=True)
157 Записывает в self.trigger_stop_button значение self.add_control_button( ':/icons/images/icon_trigger_stop_disabled.png', icon_hover=':/icons/images/icon_trigger_stop_hover.png', icon_disabled=':/icons/images/icon_trigger_stop_disabled.png', icon_on=':/icons/images/icon_trigger_stop.png', icon_hover_on=':/icons/images/icon_trigger_stop_hover.png', icon_disabled_on=':/icons/images/icon_trigger_stop_disabled.png', tool_tip='Trigger when recording stops', checkable=True, checked=True)
167 Записывает в self.connect_button значение self.add_control_button( ':/icons/images/icon_connect.png', icon_hover=':/icons/images/icon_connect_hover.png', icon_disabled=':/icons/images/icon_connect_disabled.png', icon_on=':/icons/images/icon_connected.png', icon_hover_on=':/icons/images/icon_connected_hover.png', icon_disabled_on=':/icons/images/icon_connected_disabled.png', tool_tip='Connect/Disconnect from listener')
176 Вызывает self.trigger_start_button.clicked.connect(self.trigger_start_clicked)
177 Вызывает self.trigger_stop_button.clicked.connect(self.trigger_stop_clicked)
178 Вызывает self.connect_button.clicked.connect(self.connect_button_clicked)
181 Вызывает self.trigger_start_button.setDisabled(True)
182 Вызывает self.trigger_stop_button.setDisabled(True)
```

<a id="sym-2113646"></a>

## trigger_start_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 184 · function

```
trigger_start_clicked(self)
```

AST · строки 184–188

```
185 Если self.trigger_start_button.isChecked()
186   Вызывает self.signal_device_widget_trigger_start_toggled.emit(self, True)
187 Иначе
188   Вызывает self.signal_device_widget_trigger_start_toggled.emit(self, False)
```

<a id="sym-2113647"></a>

## trigger_stop_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 190 · function

```
trigger_stop_clicked(self)
```

AST · строки 190–194

```
191 Если self.trigger_stop_button.isChecked()
192   Вызывает self.signal_device_widget_trigger_stop_toggled.emit(self, True)
193 Иначе
194   Вызывает self.signal_device_widget_trigger_stop_toggled.emit(self, False)
```

<a id="sym-2113648"></a>

## connect_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 196 · function

```
connect_button_clicked(self)
```

AST · строки 196–200

```
197 Если self.connect_button.isChecked()
198   Вызывает self._connect()
199 Иначе
200   Вызывает self._disconnect()
```

<a id="sym-2113649"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 202 · function

```
_connect(self)
```

AST · строки 202–211

```
204 Вызывает self.connect_button.setChecked(True)
207 Вызывает self.trigger_start_button.setDisabled(False)
208 Вызывает self.trigger_stop_button.setDisabled(False)
211 Вызывает self.signal_device_widget_connect.emit(self)
```

<a id="sym-2113650"></a>

## _disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/plugin_shogun.py, строка 213 · function

```
_disconnect(self)
```

AST · строки 213–222

```
215 Вызывает self.connect_button.setChecked(False)
218 Вызывает self.trigger_start_button.setDisabled(True)
219 Вызывает self.trigger_stop_button.setDisabled(True)
222 Вызывает self.signal_device_widget_disconnect.emit(self)
```

<a id="sym-2113651"></a>

## read_file_contents

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/setup.py, строка 8 · function

```
read_file_contents(file_path)
```

AST · строки 8–16

```
9 Операция — '''Reads the contents of a file returning it as a string.'''
11 Защищённый блок — try
12   В контексте — with open(file_path) as file_
13     Возвращает file_.read()
14   Обработчик исключения — except: #pylint: disable=W0702
15     Операция — print 'Failed to read [' + file_path + ']'
16     Возвращает ''
```

<a id="sym-2113652"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/application_services.py, строка 53 · function

```
__init__(self, client)
```

AST · строки 53–55

```
54 Операция — """Initialises ApplicationServices with a Client and checks if interface is supported."""
55 Вызывает super(ApplicationServices, self).__init__(client)
```

<a id="sym-2113653"></a>

## shutdown

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/application_services.py, строка 57 · function

```
shutdown(self)
```

AST · строки 57–65

```
58 Операция — """Shutdown the application, closing all device connections.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If application is in a mode that prevents shutdown.
        blocking_mode < string >: Application mode preventing shutdown (if any).
    """
65 Возвращает self.client.send_command("ApplicationServices.Shutdown")
```

<a id="sym-2113654"></a>

## load_system_configuration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/application_services.py, строка 67 · function

```
load_system_configuration(self, file_path)
```

AST · строки 67–80

```
68 Операция — """Load a system configuration from file.

    The file path must be accessible from the remote host

    Args:
        file_path < string >: Absolute path to system file.

    Return:
        return < Result >: Ok - On success.
            NotFound - If system file does not exist.
            FileIOFailure - If system file could not be loaded.
    """
80 Возвращает self.client.send_command("ApplicationServices.LoadSystemConfiguration", file_path)
```

<a id="sym-2113655"></a>

## save_system_configuration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/application_services.py, строка 82 · function

```
save_system_configuration(self, file_path)
```

AST · строки 82–94

```
83 Операция — """Save system configuration to a file.

    The file path must be accessible from the remote host

    Args:
        file_path < string >: Absolute path to desired location of system file.

    Return:
        return < Result >: Ok - On success.
            FileIOFailure - If system file could not be saved.
    """
94 Возвращает self.client.send_command("ApplicationServices.SaveSystemConfiguration", file_path)
```

<a id="sym-2113656"></a>

## license_details

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/application_services.py, строка 96 · function

```
license_details(self)
```

AST · строки 96–105

```
97 Операция — """Provides the type of license currently active and the days remaining if appropriate.

    Return:
        return < Result >: Ok - On success.
        type < ApplicationServices.ELicenseType >: The type of license in use.
        time_limited < bool >: Does the license have a time limit?
        days < int >: The number of days remaining.
    """
105 Возвращает self.client.send_command("ApplicationServices.LicenseDetails")
```

<a id="sym-2113657"></a>

## license_info

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/application_services.py, строка 107 · function

```
license_info(self)
```

AST · строки 107–114

```
108 Операция — """Provides a user facing description of the licensing state including information about the license type and network details or duration as appropriate.

    Return:
        return < Result >: Ok - On success.
        description < string >: A string that describes the licensing state.
    """
114 Возвращает self.client.send_command("ApplicationServices.LicenseInfo")
```

<a id="sym-2113658"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 44 · function

```
__init__(self)
```

AST · строки 44–49

```
45 Операция — """Initialiser for WandWaveProgressData."""
46 Записывает в self.device_urn значение ""
47 Записывает в self.wand_count значение 0
48 Записывает в self.image_error значение 0.0
49 Записывает в self.is_calibrated значение False
```

<a id="sym-2113659"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 51 · function

```
__str__(self)
```

AST · строки 51–53

```
52 Операция — """Provide JSON string representation for WandWaveProgressData."""
53 Возвращает SchemaServices.write(self)
```

<a id="sym-2113660"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 107 · function

```
__init__(self, client)
```

AST · строки 107–109

```
108 Операция — """Initialises CameraCalibrationServices with a Client and checks if interface is supported."""
109 Вызывает super(CameraCalibrationServices, self).__init__(client)
```

<a id="sym-2113661"></a>

## import_camera_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 111 · function

```
import_camera_calibration(self, file_path)
```

AST · строки 111–125

```
112 Операция — """Import a camera calibration from file (*.

    mcp *.xcp). The file path must be accessible from the remote host

    Args:
        file_path < string >: Absolute path to camera calibration file.

    Return:
        return < Result >: Ok - On success.
            NotFound - If file does not exist.
            NotSupported - If file extension is not '.mcp' or '.xcp'.
            FileIOFailure - If file could not be loaded.
    """
125 Возвращает self.client.send_command("CameraCalibrationServices.ImportCameraCalibration", file_path)
```

<a id="sym-2113662"></a>

## export_camera_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 127 · function

```
export_camera_calibration(self, file_path)
```

AST · строки 127–140

```
128 Операция — """Export a camera calibration to an XCP file (*.

    xcp). The file path must be accessible from the remote host

    Args:
        file_path < string >: Absolute path to desired location of camera calibration file.

    Return:
        return < Result >: Ok - On success.
            NotSupported - If file extension is not '.xcp'.
            FileIOFailure - If file could not be saved.
    """
140 Возвращает self.client.send_command("CameraCalibrationServices.ExportCameraCalibration", file_path)
```

<a id="sym-2113663"></a>

## clear_camera_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 142 · function

```
clear_camera_calibration(self)
```

AST · строки 142–148

```
143 Операция — """Clear the current camera calibration.

    Return:
        return < Result >: Ok - On success.
    """
148 Возвращает self.client.send_command("CameraCalibrationServices.ClearCameraCalibration")
```

<a id="sym-2113664"></a>

## start_masking

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 150 · function

```
start_masking(self)
```

AST · строки 150–158

```
151 Операция — """Start masking out unwanted infra-red light sources in all cameras.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If the system isn't able to start this operation.
        camera_calibration_session_id < int >: Id for the new camera calibration session.
    """
158 Возвращает self.client.send_command("CameraCalibrationServices.StartMasking")
```

<a id="sym-2113665"></a>

## stop_masking

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 160 · function

```
stop_masking(self, camera_calibration_session_id)
```

AST · строки 160–170

```
161 Операция — """Stop masking and save the camera masks in the camera masks.

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a masking session.
    """
170 Возвращает self.client.send_command("CameraCalibrationServices.StopMasking", camera_calibration_session_id)
```

<a id="sym-2113666"></a>

## cancel_masking

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 172 · function

```
cancel_masking(self, camera_calibration_session_id)
```

AST · строки 172–184

```
173 Операция — """Cancel masking.

    No changes will be made to the camera masks

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a masking session.
    """
184 Возвращает self.client.send_command("CameraCalibrationServices.CancelMasking", camera_calibration_session_id)
```

<a id="sym-2113667"></a>

## start_wand_wave

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 186 · function

```
start_wand_wave(self)
```

AST · строки 186–194

```
187 Операция — """Start a wand wave to compute the relative poses of cameras in the system.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If the system isn't able to start this operation.
        camera_calibration_session_id < int >: Id for the new camera calibration session.
    """
194 Возвращает self.client.send_command("CameraCalibrationServices.StartWandWave")
```

<a id="sym-2113668"></a>

## stop_wand_wave

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 196 · function

```
stop_wand_wave(self, camera_calibration_session_id)
```

AST · строки 196–206

```
197 Операция — """Stop the wand wave and save the new camera calibration.

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a wand wave session.
    """
206 Возвращает self.client.send_command("CameraCalibrationServices.StopWandWave", camera_calibration_session_id)
```

<a id="sym-2113669"></a>

## cancel_wand_wave

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 208 · function

```
cancel_wand_wave(self, camera_calibration_session_id)
```

AST · строки 208–220

```
209 Операция — """Cancel the wand wave.

    No changes will be made to the camera calibration

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a wand wave session.
    """
220 Возвращает self.client.send_command("CameraCalibrationServices.CancelWandWave", camera_calibration_session_id)
```

<a id="sym-2113670"></a>

## wand_wave_progress

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 222 · function

```
wand_wave_progress(self, camera_calibration_session_id)
```

AST · строки 222–235

```
223 Операция — """Get the current wand wave progress.

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If session is not the latest wand wave session.
        state < CameraCalibrationServices.ECameraCalibrationState >: Current calibration session state.
        percentage_complete < int >: Percentage towards completion of current state.
        camera_wand_wave_progress < [CameraCalibrationServices.WandWaveProgressData] >: Wand wave progress data for each camera.
    """
235 Возвращает self.client.send_command("CameraCalibrationServices.WandWaveProgress", camera_calibration_session_id)
```

<a id="sym-2113671"></a>

## start_set_origin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 237 · function

```
start_set_origin(self)
```

AST · строки 237–245

```
238 Операция — """Prepare to set the camera calibration origin.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If the system isn't able to start this operation.
        camera_calibration_session_id < int >: Id for the new camera calibration session.
    """
245 Возвращает self.client.send_command("CameraCalibrationServices.StartSetOrigin")
```

<a id="sym-2113672"></a>

## set_origin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 247 · function

```
set_origin(self, camera_calibration_session_id)
```

AST · строки 247–258

```
248 Операция — """Set the camera calibration origin to the calibration object pose, and save the new camera calibration.

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a set origin session.
            Failed - If calibration object was not detected.
    """
258 Возвращает self.client.send_command("CameraCalibrationServices.SetOrigin", camera_calibration_session_id)
```

<a id="sym-2113673"></a>

## cancel_set_origin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 260 · function

```
cancel_set_origin(self, camera_calibration_session_id)
```

AST · строки 260–272

```
261 Операция — """Cancel setting the camera calibration origin.

    No changes will be made to the camera calibration

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a set origin session.
    """
272 Возвращает self.client.send_command("CameraCalibrationServices.CancelSetOrigin", camera_calibration_session_id)
```

<a id="sym-2113674"></a>

## set_origin_progress

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 274 · function

```
set_origin_progress(self, camera_calibration_session_id)
```

AST · строки 274–286

```
275 Операция — """Get the current set origin progress.

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If session is not the latest set origin session.
        calibration_state < CameraCalibrationServices.ECameraCalibrationState >: Current camera calibration session state.
        set_origin_ready_state < CameraCalibrationServices.ESetOriginReadyState >: State of set origin readiness.
    """
286 Возвращает self.client.send_command("CameraCalibrationServices.SetOriginProgress", camera_calibration_session_id)
```

<a id="sym-2113675"></a>

## start_set_floor_plane

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 288 · function

```
start_set_floor_plane(self)
```

AST · строки 288–296

```
289 Операция — """Prepare to set the camera calibration floor plane, using 3 or more markers placed on the floor.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If the system isn't able to start this operation.
        camera_calibration_session_id < int >: Id for the new camera calibration session.
    """
296 Возвращает self.client.send_command("CameraCalibrationServices.StartSetFloorPlane")
```

<a id="sym-2113676"></a>

## set_floor_plane

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 298 · function

```
set_floor_plane(self, camera_calibration_session_id)
```

AST · строки 298–309

```
299 Операция — """Set the camera calibration floor plane from the marker positions, and save the new camera calibration.

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a set origin session.
            Failed - If floor plane could not be computed from marker detections.
    """
309 Возвращает self.client.send_command("CameraCalibrationServices.SetFloorPlane", camera_calibration_session_id)
```

<a id="sym-2113677"></a>

## cancel_set_floor_plane

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 311 · function

```
cancel_set_floor_plane(self, camera_calibration_session_id)
```

AST · строки 311–323

```
312 Операция — """Cancel setting the camera calibration origin.

    No changes will be made to the camera calibration

    Args:
        camera_calibration_session_id < int >: Camera calibration session id.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If session is not in progress or is not a set origin session.
    """
323 Возвращает self.client.send_command("CameraCalibrationServices.CancelSetFloorPlane", camera_calibration_session_id)
```

<a id="sym-2113678"></a>

## latest_camera_calibration_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 325 · function

```
latest_camera_calibration_state(self)
```

AST · строки 325–334

```
326 Операция — """Get the latest camera calibration state.

    Return:
        return < Result >: Ok - On success.
        camera_calibration_session_id < int >: Latest camera calibration session id.
        type < CameraCalibrationServices.ECameraCalibrationType >: Latest camera calibration session type.
        state < CameraCalibrationServices.ECameraCalibrationState >: Latest camera calibration session state.
    """
334 Возвращает self.client.send_command("CameraCalibrationServices.LatestCameraCalibrationState")
```

<a id="sym-2113679"></a>

## add_latest_camera_calibration_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 336 · function

```
add_latest_camera_calibration_changed_callback(self, function)
```

AST · строки 336–344

```
337 Операция — """Callback issued whenever the latest calibration changes.

    Args:
        camera_calibration_session_id < int >: Latest camera calibration session id.
        type < CameraCalibrationServices.ECameraCalibrationType >: Current camera calibration session type.
        state < CameraCalibrationServices.ECameraCalibrationState >: Current camera calibration session state.
    """
344 Возвращает self.client.add_callback("CameraCalibrationServices.LatestCameraCalibrationChangedCallback", function)
```

<a id="sym-2113680"></a>

## remove_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/camera_calibration_services.py, строка 346 · function

```
remove_callback(self, callback_id)
```

AST · строки 346–348

```
347 Операция — """remove callback of any type using the id supplied when it was added."""
348 Возвращает self.client.remove_callback(callback_id)
```

<a id="sym-2113681"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 59 · function

```
__init__(self, client)
```

AST · строки 59–61

```
60 Операция — """Initialises CaptureServices with a Client and checks if interface is supported."""
61 Вызывает super(CaptureServices, self).__init__(client)
```

<a id="sym-2113682"></a>

## set_capture_folder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 63 · function

```
set_capture_folder(self, folder)
```

AST · строки 63–73

```
64 Операция — """Set the path for the default capture folder.

    Args:
        folder < string >: Path to a valid folder.

    Return:
        return < Result >: Ok - On success.
            InvalidArgument - If path does not correspond to a valid folder, or folder does not exist.
    """
73 Возвращает self.client.send_command("CaptureServices.SetCaptureFolder", folder)
```

<a id="sym-2113683"></a>

## capture_folder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 75 · function

```
capture_folder(self)
```

AST · строки 75–82

```
76 Операция — """Get the default capture folder path.

    Return:
        return < Result >: Ok - On success.
        folder < string >: The default folder path.
    """
82 Возвращает self.client.send_command("CaptureServices.CaptureFolder")
```

<a id="sym-2113684"></a>

## set_capture_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 84 · function

```
set_capture_name(self, name)
```

AST · строки 84–94

```
85 Операция — """Set the name for the next capture.

    Args:
        name < string >: Name suitable for use in file names.

    Return:
        return < Result >: Ok - On success.
            InvalidArgument - If the name includes invalid characters.
    """
94 Возвращает self.client.send_command("CaptureServices.SetCaptureName", name)
```

<a id="sym-2113685"></a>

## capture_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 96 · function

```
capture_name(self)
```

AST · строки 96–103

```
97 Операция — """Get the name for the next capture.

    Return:
        return < Result >: Ok - On success.
        name < string >: Name for the next capture.
    """
103 Возвращает self.client.send_command("CaptureServices.CaptureName")
```

<a id="sym-2113686"></a>

## set_capture_description

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 105 · function

```
set_capture_description(self, description)
```

AST · строки 105–114

```
106 Операция — """Set the description for the next capture.

    Args:
        description < string >: Description for the next capture.

    Return:
        return < Result >: Ok - On success.
    """
114 Возвращает self.client.send_command("CaptureServices.SetCaptureDescription", description)
```

<a id="sym-2113687"></a>

## capture_description

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 116 · function

```
capture_description(self)
```

AST · строки 116–123

```
117 Операция — """Get the description for the next capture.

    Return:
        return < Result >: Ok - On success.
        description < string >: Description for the next capture.
    """
123 Возвращает self.client.send_command("CaptureServices.CaptureDescription")
```

<a id="sym-2113688"></a>

## set_capture_notes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 125 · function

```
set_capture_notes(self, notes)
```

AST · строки 125–134

```
126 Операция — """Set the notes for the next capture.

    Args:
        notes < string >: Notes for the next capture.

    Return:
        return < Result >: Ok - On success.
    """
134 Возвращает self.client.send_command("CaptureServices.SetCaptureNotes", notes)
```

<a id="sym-2113689"></a>

## capture_notes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 136 · function

```
capture_notes(self)
```

AST · строки 136–143

```
137 Операция — """Get the notes for the next capture.

    Return:
        return < Result >: Ok - On success.
        notes < string >: Notes for the next capture.
    """
143 Возвращает self.client.send_command("CaptureServices.CaptureNotes")
```

<a id="sym-2113690"></a>

## add_take_info_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 145 · function

```
add_take_info_changed_callback(self, function)
```

AST · строки 145–150

```
146 Операция — """Callback issued whenever any take info has changed.

    This includes the capture folder, capture name, capture description and capture notes
    """
150 Возвращает self.client.add_callback("CaptureServices.TakeInfoChangedCallback", function)
```

<a id="sym-2113691"></a>

## set_capture_processed_data_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 152 · function

```
set_capture_processed_data_enabled(self, enable)
```

AST · строки 152–161

```
153 Операция — """Enable or disable processed data capture.

    Args:
        enable < bool >: Enable if true, otherwise disable

    Return:
        return < Result >: Ok - On success.
    """
161 Возвращает self.client.send_command("CaptureServices.SetCaptureProcessedDataEnabled", enable)
```

<a id="sym-2113692"></a>

## capture_processed_data_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 163 · function

```
capture_processed_data_enabled(self)
```

AST · строки 163–170

```
164 Операция — """Determine if processed data capture is enabled.

    Return:
        return < Result >: Ok - On success.
        enable < bool >: True if enabled, otherwise false.
    """
170 Возвращает self.client.send_command("CaptureServices.CaptureProcessedDataEnabled")
```

<a id="sym-2113693"></a>

## set_capture_video_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 172 · function

```
set_capture_video_enabled(self, enable)
```

AST · строки 172–181

```
173 Операция — """Enable or disable video capture.

    Args:
        enable < bool >: Enable if true, otherwise disable

    Return:
        return < Result >: Ok - On success.
    """
181 Возвращает self.client.send_command("CaptureServices.SetCaptureVideoEnabled", enable)
```

<a id="sym-2113694"></a>

## capture_video_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 183 · function

```
capture_video_enabled(self)
```

AST · строки 183–190

```
184 Операция — """Determine if video capture is enabled.

    Return:
        return < Result >: Ok - On success.
        enable < bool >: True if enabled, otherwise false.
    """
190 Возвращает self.client.send_command("CaptureServices.CaptureVideoEnabled")
```

<a id="sym-2113695"></a>

## add_capture_options_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 192 · function

```
add_capture_options_changed_callback(self, function)
```

AST · строки 192–197

```
193 Операция — """Callback issued whenever capture options have changed.

    This includes whether to capture processed data and video
    """
197 Возвращает self.client.add_callback("CaptureServices.CaptureOptionsChangedCallback", function)
```

<a id="sym-2113696"></a>

## set_start_on_timecode_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 199 · function

```
set_start_on_timecode_enabled(self, enable)
```

AST · строки 199–208

```
200 Операция — """Enable or disable 'Start on Timecode'.

    Args:
        enable < bool >: Enable if true, otherwise disable

    Return:
        return < Result >: Ok - On success.
    """
208 Возвращает self.client.send_command("CaptureServices.SetStartOnTimecodeEnabled", enable)
```

<a id="sym-2113697"></a>

## start_on_timecode_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 210 · function

```
start_on_timecode_enabled(self)
```

AST · строки 210–217

```
211 Операция — """Determine if 'Start on Timecode' is enabled.

    Return:
        return < Result >: Ok - On success.
        enable < bool >: True if enabled, otherwise false.
    """
217 Возвращает self.client.send_command("CaptureServices.StartOnTimecodeEnabled")
```

<a id="sym-2113698"></a>

## set_start_timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 219 · function

```
set_start_timecode(self, hours, minutes, seconds, frames)
```

AST · строки 219–231

```
220 Операция — """Set the starting timecode if using 'Start on Timecode.

    Args:
        hours < int >: The timecode hour count
        minutes < int >: The timecode minute count
        seconds < int >: The timecode second count
        frames < int >: The timecode frame count

    Return:
        return < Result >: Ok - On success.
    """
231 Возвращает self.client.send_command("CaptureServices.SetStartTimecode", hours, minutes, seconds, frames)
```

<a id="sym-2113699"></a>

## start_timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 233 · function

```
start_timecode(self)
```

AST · строки 233–243

```
234 Операция — """The timecode that will be used by 'Start on Timecode'.

    Return:
        return < Result >: Ok - On success.
        hours < int >: The timecode hour count
        minutes < int >: The timecode minute count
        seconds < int >: The timecode second count
        frames < int >: The timecode frame count
    """
243 Возвращает self.client.send_command("CaptureServices.StartTimecode")
```

<a id="sym-2113700"></a>

## set_stop_on_timecode_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 245 · function

```
set_stop_on_timecode_enabled(self, enable)
```

AST · строки 245–254

```
246 Операция — """Enable or disable 'Stop on Timecode'.

    Args:
        enable < bool >: Enable if true, otherwise disable

    Return:
        return < Result >: Ok - On success.
    """
254 Возвращает self.client.send_command("CaptureServices.SetStopOnTimecodeEnabled", enable)
```

<a id="sym-2113701"></a>

## stop_on_timecode_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 256 · function

```
stop_on_timecode_enabled(self)
```

AST · строки 256–263

```
257 Операция — """Determine if 'Stop on Timecode' is enabled.

    Return:
        return < Result >: Ok - On success.
        enable < bool >: True if enabled, otherwise false.
    """
263 Возвращает self.client.send_command("CaptureServices.StopOnTimecodeEnabled")
```

<a id="sym-2113702"></a>

## set_stop_timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 265 · function

```
set_stop_timecode(self, hours, minutes, seconds, frames)
```

AST · строки 265–277

```
266 Операция — """Set the stopping timecode if using 'Stop on Timecode.

    Args:
        hours < int >: The timecode hour count
        minutes < int >: The timecode minute count
        seconds < int >: The timecode second count
        frames < int >: The timecode frame count

    Return:
        return < Result >: Ok - On success.
    """
277 Возвращает self.client.send_command("CaptureServices.SetStopTimecode", hours, minutes, seconds, frames)
```

<a id="sym-2113703"></a>

## stop_timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 279 · function

```
stop_timecode(self)
```

AST · строки 279–289

```
280 Операция — """The timecode that will be used by 'Stop on Timecode'.

    Return:
        return < Result >: Ok - On success.
        hours < int >: The timecode hour count
        minutes < int >: The timecode minute count
        seconds < int >: The timecode second count
        frames < int >: The timecode frame count
    """
289 Возвращает self.client.send_command("CaptureServices.StopTimecode")
```

<a id="sym-2113704"></a>

## set_limit_capture_duration_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 291 · function

```
set_limit_capture_duration_enabled(self, enable)
```

AST · строки 291–300

```
292 Операция — """Enable or disable capture duration limit.

    Args:
        enable < bool >: Enable if true, otherwise disable

    Return:
        return < Result >: Ok - On success.
    """
300 Возвращает self.client.send_command("CaptureServices.SetLimitCaptureDurationEnabled", enable)
```

<a id="sym-2113705"></a>

## limit_capture_duration_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 302 · function

```
limit_capture_duration_enabled(self)
```

AST · строки 302–309

```
303 Операция — """Determine if capture duration limit is enabled.

    Return:
        return < Result >: Ok - On success.
        enable < bool >: True if enabled, otherwise false.
    """
309 Возвращает self.client.send_command("CaptureServices.LimitCaptureDurationEnabled")
```

<a id="sym-2113706"></a>

## set_duration_limit_in_seconds

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 311 · function

```
set_duration_limit_in_seconds(self, seconds)
```

AST · строки 311–320

```
312 Операция — """Set the maximum capture duration in seconds (if using capture duration limit).

    Args:
        seconds < float >: The maximum duration in seconds

    Return:
        return < Result >: Ok - On success.
    """
320 Возвращает self.client.send_command("CaptureServices.SetDurationLimitInSeconds", seconds)
```

<a id="sym-2113707"></a>

## duration_limit_in_seconds

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 322 · function

```
duration_limit_in_seconds(self)
```

AST · строки 322–329

```
323 Операция — """Get the maximum capture duration in seconds (if using capture duration limit).

    Return:
        return < Result >: Ok - On success.
        seconds < float >: The maximum duration in seconds.
    """
329 Возвращает self.client.send_command("CaptureServices.DurationLimitInSeconds")
```

<a id="sym-2113708"></a>

## add_auto_capture_options_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 331 · function

```
add_auto_capture_options_changed_callback(self, function)
```

AST · строки 331–336

```
332 Операция — """Callback issued whenever auto capture options have changed.

    This start and stop on timecode options and capture duration limit options
    """
336 Возвращает self.client.add_callback("CaptureServices.AutoCaptureOptionsChangedCallback", function)
```

<a id="sym-2113709"></a>

## start_capture

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 338 · function

```
start_capture(self)
```

AST · строки 338–348

```
339 Операция — """Start or Arm a capture using current settings.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If application is not ready to capture or a capture in already in progress.
            InvalidSettings - If any capture settings were invalid.
            Failed - On any other failure.
        id < int >: A non-zero identifier that uniquely identifies this capture.
    """
348 Возвращает self.client.send_command("CaptureServices.StartCapture")
```

<a id="sym-2113710"></a>

## stop_capture

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 350 · function

```
stop_capture(self, id)
```

AST · строки 350–360

```
351 Операция — """Stop a capture that is in progress.

    Args:
        id < int >: The id of the capture to stop, or zero to stop any capture that is in progress.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If the specified capture is not in progress.
    """
360 Возвращает self.client.send_command("CaptureServices.StopCapture", id)
```

<a id="sym-2113711"></a>

## cancel_capture

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 362 · function

```
cancel_capture(self, id)
```

AST · строки 362–372

```
363 Операция — """Cancel a capture that is in progress.

    Args:
        id < int >: The id of the capture to cancel, or zero to cancel any capture that is in progress.

    Return:
        return < Result >: Ok - On success.
            NotPermitted - If the specified capture is not in progress.
    """
372 Возвращает self.client.send_command("CaptureServices.CancelCapture", id)
```

<a id="sym-2113712"></a>

## latest_capture_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 374 · function

```
latest_capture_state(self)
```

AST · строки 374–383

```
375 Операция — """Get the current state of the most recently started capture.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If there have been no captures.
        id < int >: Id of the latest capture.
        state < CaptureServices.EState >: The capture's state.
    """
383 Возвращает self.client.send_command("CaptureServices.LatestCaptureState")
```

<a id="sym-2113713"></a>

## latest_capture_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 385 · function

```
latest_capture_name(self)
```

AST · строки 385–394

```
386 Операция — """Get the name of the most recently started capture.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If there have been no captures.
        id < int >: Id of the latest capture.
        name < string >: Name of the capture.
    """
394 Возвращает self.client.send_command("CaptureServices.LatestCaptureName")
```

<a id="sym-2113714"></a>

## latest_capture_timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 396 · function

```
latest_capture_timecode(self)
```

AST · строки 396–405

```
397 Операция — """Get the start timecode of the most recently started capture.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If there have been no captures.
        id < int >: Id of the latest capture.
        timecode < Timecode135MHz >: The capture's start timecode.
    """
405 Возвращает self.client.send_command("CaptureServices.LatestCaptureTimecode")
```

<a id="sym-2113715"></a>

## latest_capture_file_paths

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 407 · function

```
latest_capture_file_paths(self)
```

AST · строки 407–418

```
408 Операция — """Get the full paths of the files written by the most recent capture.

    Note that this information will be unavailable until the capture is complete

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If there have been no captures.
        id < int >: Id of the latest capture.
        file_paths < [string] >: List of paths to files generated.
    """
418 Возвращает self.client.send_command("CaptureServices.LatestCaptureFilePaths")
```

<a id="sym-2113716"></a>

## latest_capture_errors

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 420 · function

```
latest_capture_errors(self)
```

AST · строки 420–429

```
421 Операция — """Get any errors relating to the most recently started capture.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If there have been no captures.
        id < int >: Id of the latest capture.
        errors < [string] >: Details of any errors that occurred.
    """
429 Возвращает self.client.send_command("CaptureServices.LatestCaptureErrors")
```

<a id="sym-2113717"></a>

## add_latest_capture_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 431 · function

```
add_latest_capture_changed_callback(self, function)
```

AST · строки 431–441

```
432 Операция — """Callback issued whenever any information pertaining to the latest capture changes.

    The callback supplies both the id and the state of the latest capture. You are guaranteed to receive a callback for every
    capture state transition and you may also receive additional callbacks when other information relating to the capture changes

    Args:
        id < int >: Id of the latest capture.
        state < CaptureServices.EState >: The state of the latest capture.
    """
441 Возвращает self.client.add_callback("CaptureServices.LatestCaptureChangedCallback", function)
```

<a id="sym-2113718"></a>

## remove_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/capture_services.py, строка 443 · function

```
remove_callback(self, callback_id)
```

AST · строки 443–445

```
444 Операция — """remove callback of any type using the id supplied when it was added."""
445 Возвращает self.client.remove_callback(callback_id)
```

<a id="sym-2113719"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 56 · function

```
__init__(self, client)
```

AST · строки 56–58

```
57 Операция — """Initialises LogServices with a Client and checks if interface is supported."""
58 Вызывает super(LogServices, self).__init__(client)
```

<a id="sym-2113720"></a>

## global_log_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 60 · function

```
global_log_level(self)
```

AST · строки 60–69

```
61 Операция — """Get the global log level.

    All categories will log at this level unless specifically overriden

    Return:
        return < Result >: Ok - On success.
        log_level < LogServices.ELogLevel >: Global log level.
    """
69 Возвращает self.client.send_command("LogServices.GlobalLogLevel")
```

<a id="sym-2113721"></a>

## set_global_log_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 71 · function

```
set_global_log_level(self, log_level)
```

AST · строки 71–82

```
72 Операция — """Set the global log level.

    All categories will log at this level unless specifically overriden

    Args:
        log_level < LogServices.ELogLevel >: Global log level.

    Return:
        return < Result >: Ok - On success.
    """
82 Возвращает self.client.send_command("LogServices.SetGlobalLogLevel", log_level)
```

<a id="sym-2113722"></a>

## log_categories

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 84 · function

```
log_categories(self)
```

AST · строки 84–93

```
85 Операция — """Get the current log categories.

    The categories may be updated as additional messages are logged

    Return:
        return < Result >: Ok - On success.
        categories < [string] >: Log category names.
    """
93 Возвращает self.client.send_command("LogServices.LogCategories")
```

<a id="sym-2113723"></a>

## category_log_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 95 · function

```
category_log_level(self, category)
```

AST · строки 95–107

```
96 Операция — """Get the log level for this category.

    Args:
        category < string >: Category name.

    Return:
        return < Result >: Ok - On success.
            NotFound - There is no category with the specified name.
        log_level < LogServices.ELogLevel >: Category log level.
        use_global_level < bool >: If this category is using the global log level.
    """
107 Возвращает self.client.send_command("LogServices.CategoryLogLevel", category)
```

<a id="sym-2113724"></a>

## set_category_log_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 109 · function

```
set_category_log_level(self, category, log_level)
```

AST · строки 109–119

```
110 Операция — """Set the log level for this category, overriding the global log level.

    Args:
        category < string >: Category name.
        log_level < LogServices.ELogLevel >: Category log level.

    Return:
        return < Result >: Ok - On success.
    """
119 Возвращает self.client.send_command("LogServices.SetCategoryLogLevel", category, log_level)
```

<a id="sym-2113725"></a>

## clear_category_log_level

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 121 · function

```
clear_category_log_level(self, category)
```

AST · строки 121–130

```
122 Операция — """Clear the log level for this category, so that the global log level is used instead.

    Args:
        category < string >: Category name.

    Return:
        return < Result >: Ok - On success.
    """
130 Возвращает self.client.send_command("LogServices.ClearCategoryLogLevel", category)
```

<a id="sym-2113726"></a>

## log

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/log_services.py, строка 132 · function

```
log(self, category, log_level, message)
```

AST · строки 132–143

```
133 Операция — """Send a message to the application log.

    Args:
        category < string >: Category name.
        log_level < LogServices.ELogLevel >: Level to log at.
        message < string >: Text to log.

    Return:
        return < Result >: Ok - On success.
    """
143 Возвращает self.client.send_command("LogServices.Log", category, log_level, message)
```

<a id="sym-2113727"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 51 · function

```
__init__(self, client)
```

AST · строки 51–53

```
52 Операция — """Initialises SubjectCalibrationServices with a Client and checks if interface is supported."""
53 Вызывает super(SubjectCalibrationServices, self).__init__(client)
```

<a id="sym-2113728"></a>

## can_start_subject_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 55 · function

```
can_start_subject_calibration(self)
```

AST · строки 55–62

```
56 Операция — """Is the system able to initiate subject calibration?.

    Return:
        return < bool >: True - If you can start subject calibration.
        reason < string >: The reason why subject calibration cannot be initiated.
    """
62 Возвращает self.client.send_command("SubjectCalibrationServices.CanStartSubjectCalibration")
```

<a id="sym-2113729"></a>

## can_start_subject_recalibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 64 · function

```
can_start_subject_recalibration(self)
```

AST · строки 64–71

```
65 Операция — """Is the system able to initiate subject re-calibration?.

    Return:
        return < bool >: True - If you can start subject re-calibration.
        reason < string >: The reason why subject re-calibration cannot be initiated.
    """
71 Возвращает self.client.send_command("SubjectCalibrationServices.CanStartSubjectRecalibration")
```

<a id="sym-2113730"></a>

## can_accept_t_pose

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 73 · function

```
can_accept_t_pose(self)
```

AST · строки 73–80

```
74 Операция — """Can the system accept the current state as a T-Pose?.

    Return:
        return < bool >: True - If you can accept the current state as a T-Pose.
        reason < string >: The reason why the T-Pose cannot be selected.
    """
80 Возвращает self.client.send_command("SubjectCalibrationServices.CanAcceptTPose")
```

<a id="sym-2113731"></a>

## can_stop_subject_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 82 · function

```
can_stop_subject_calibration(self)
```

AST · строки 82–89

```
83 Операция — """Can the system stop or cancel subject calibration?.

    Return:
        return < bool >: True - If you can stop subject calibration.
        reason < string >: The reason why subject calibration cannot be ended.
    """
89 Возвращает self.client.send_command("SubjectCalibrationServices.CanStopSubjectCalibration")
```

<a id="sym-2113732"></a>

## add_can_start_subject_calibration_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 91 · function

```
add_can_start_subject_calibration_changed_callback(self, function)
```

AST · строки 91–97

```
92 Операция — """Callback issued whenever the systems ability to start subject calibration changed.

    Args:
        able < bool >: Can the system start subject calibration?
    """
97 Возвращает self.client.add_callback("SubjectCalibrationServices.CanStartSubjectCalibrationChangedCallback", function)
```

<a id="sym-2113733"></a>

## add_can_start_subject_recalibration_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 99 · function

```
add_can_start_subject_recalibration_changed_callback(self, function)
```

AST · строки 99–105

```
100 Операция — """Callback issued whenever the systems ability to start subject re-calibration changed.

    Args:
        able < bool >: Can the system start subject re-calibration?
    """
105 Возвращает self.client.add_callback("SubjectCalibrationServices.CanStartSubjectRecalibrationChangedCallback", function)
```

<a id="sym-2113734"></a>

## add_can_accept_t_pose_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 107 · function

```
add_can_accept_t_pose_changed_callback(self, function)
```

AST · строки 107–113

```
108 Операция — """Callback issued whenever the systems ability to accept a T-Pose changed.

    Args:
        able < bool >: Can the system accept a T-Pose?
    """
113 Возвращает self.client.add_callback("SubjectCalibrationServices.CanAcceptTPoseChangedCallback", function)
```

<a id="sym-2113735"></a>

## add_can_end_subject_calibration_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 115 · function

```
add_can_end_subject_calibration_changed_callback(self, function)
```

AST · строки 115–121

```
116 Операция — """Callback issued whenever the systems ability to end subject calibration or re-calibration changed.

    Args:
        able < bool >: Can the system end subject calibration?
    """
121 Возвращает self.client.add_callback("SubjectCalibrationServices.CanEndSubjectCalibrationChangedCallback", function)
```

<a id="sym-2113736"></a>

## start_subject_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 123 · function

```
start_subject_calibration(self, capture_name)
```

AST · строки 123–137

```
124 Операция — """Initiates subject calibration.

    Args:
        capture_name < string >: A capture name to use for the subject calibration files.  Leave blank to use the default.  If the name already exists in
            the capture directory it will be overwritten.

    Return:
        return < Result >: Ok - On success.
            InvalidArgument - If the capture name has invalid characters.
            NotAvailable - If calibration is currently running.
        subject_calibration_session < int >: Provides the session id for the calibration.  This is provided to to Cancel and Stop to ensure the correct subject calibration
            is being terminated.
    """
137 Возвращает self.client.send_command("SubjectCalibrationServices.StartSubjectCalibration", capture_name)
```

<a id="sym-2113737"></a>

## start_subject_recalibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 139 · function

```
start_subject_recalibration(self, capture_name)
```

AST · строки 139–155

```
140 Операция — """Initiates subject re-calibration.

    The subject to update should be named using 'set subject name'

    Args:
        capture_name < string >: A capture name to use for the subject calibration files.  Leave blank to use the default.  If the name already exists in
            the capture directory it will be overwritten.

    Return:
        return < Result >: Ok - On success.
            InvalidArgument - If the capture name has invalid characters.
            NotAvailable - If calibration is currently running.
        subject_calibration_session < int >: Provides the session id for the calibration.  This is provided to to Cancel and Stop to ensure the correct subject calibration
            is being terminated.
    """
155 Возвращает self.client.send_command("SubjectCalibrationServices.StartSubjectRecalibration", capture_name)
```

<a id="sym-2113738"></a>

## accept_t_pose

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 157 · function

```
accept_t_pose(self, subject_calibration_session)
```

AST · строки 157–166

```
158 Операция — """During calibration, mark the subject as being in the T-pose.

    Args:
        subject_calibration_session < int >: The session id for the calibration.  This will have been provided by StartSubjectCalibration or StartSubjectRecalibration.

    Return:
        return < Result >: Ok - On success.
    """
166 Возвращает self.client.send_command("SubjectCalibrationServices.AcceptTPose", subject_calibration_session)
```

<a id="sym-2113739"></a>

## cancel_subject_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 168 · function

```
cancel_subject_calibration(self, subject_calibration_session)
```

AST · строки 168–178

```
169 Операция — """Cancel the currently running subject calibration or re-calibration.

    Args:
        subject_calibration_session < int >: The session id for the calibration.  This will have been provided by StartSubjectCalibration or StartSubjectRecalibration.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If calibration is not currently running.
    """
178 Возвращает self.client.send_command("SubjectCalibrationServices.CancelSubjectCalibration", subject_calibration_session)
```

<a id="sym-2113740"></a>

## stop_subject_calibration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 180 · function

```
stop_subject_calibration(self, subject_calibration_session)
```

AST · строки 180–190

```
181 Операция — """Stop the currently running subject calibration or re-calibration.

    Args:
        subject_calibration_session < int >: The session id for the calibration.  This will have been provided by StartSubjectCalibration or StartSubjectRecalibration.

    Return:
        return < Result >: Ok - On success.
            NotAvailable - If calibration is not currently running.
    """
190 Возвращает self.client.send_command("SubjectCalibrationServices.StopSubjectCalibration", subject_calibration_session)
```

<a id="sym-2113741"></a>

## latest_subject_calibration_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 192 · function

```
latest_subject_calibration_state(self)
```

AST · строки 192–200

```
193 Операция — """Get the current state of calibration or re-calibration.

    Return:
        return < Result >: Ok - On success.
        session_id < int >: The currently executing session id.
        state < SubjectCalibrationServices.ESubjectCalibrationState >: The current state of calibration.
    """
200 Возвращает self.client.send_command("SubjectCalibrationServices.LatestSubjectCalibrationState")
```

<a id="sym-2113742"></a>

## add_latest_subject_calibration_state_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 202 · function

```
add_latest_subject_calibration_state_changed_callback(self, function)
```

AST · строки 202–209

```
203 Операция — """Callback issued whenever the calibration state changes.

    Args:
        session_id < int >: The currently executing session id.
        state < SubjectCalibrationServices.ESubjectCalibrationState >: The current state of calibration.
    """
209 Возвращает self.client.add_callback("SubjectCalibrationServices.LatestSubjectCalibrationStateChangedCallback", function)
```

<a id="sym-2113743"></a>

## set_new_subject_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 211 · function

```
set_new_subject_name(self, subject_name)
```

AST · строки 211–220

```
212 Операция — """Set the name for the subject to be created by the next subject calibration, or updated by recalibration.

    Args:
        subject_name < string >: Subject name to set.

    Return:
        return < Result >: Ok - On success.
    """
220 Возвращает self.client.send_command("SubjectCalibrationServices.SetNewSubjectName", subject_name)
```

<a id="sym-2113744"></a>

## new_subject_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 222 · function

```
new_subject_name(self)
```

AST · строки 222–230

```
223 Операция — """The name for the subject to be created by the next subject calibration, or updated by recalibration.

    Return:
        return < Result >: Ok - On success.
            InvalidArgument - If the name contains .
        subject_name < string >: The subject name.
    """
230 Возвращает self.client.send_command("SubjectCalibrationServices.NewSubjectName")
```

<a id="sym-2113745"></a>

## subject_labelling_templates

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 232 · function

```
subject_labelling_templates(self)
```

AST · строки 232–239

```
233 Операция — """The set of templates available for generating the labeling skeleton.

    Return:
        return < Result >: Ok - On success.
        labelling_templates < [string] >: The set of labeling templates.
    """
239 Возвращает self.client.send_command("SubjectCalibrationServices.SubjectLabellingTemplates")
```

<a id="sym-2113746"></a>

## set_subject_labelling_template

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 241 · function

```
set_subject_labelling_template(self, labelling_template)
```

AST · строки 241–253

```
242 Операция — """Set the template for generating the labeling skeleton.

    Should be from the set provided by SubjectLabellingTemplates

    Args:
        labelling_template < string >: The labeling template to use for the next subject calibration.

    Return:
        return < Result >: Ok - On success.
            NotFound - The provided template name is not available.
    """
253 Возвращает self.client.send_command("SubjectCalibrationServices.SetSubjectLabellingTemplate", labelling_template)
```

<a id="sym-2113747"></a>

## subject_labelling_template

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 255 · function

```
subject_labelling_template(self)
```

AST · строки 255–263

```
256 Операция — """The template for generating the labeling skeleton.

    Return:
        return < Result >: Ok - On success.
        labelling_template < string >: The labeling template to use for the next subject calibration.
        labelling_template_path < string >: The full path to the template.
    """
263 Возвращает self.client.send_command("SubjectCalibrationServices.SubjectLabellingTemplate")
```

<a id="sym-2113748"></a>

## subject_solving_templates

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 265 · function

```
subject_solving_templates(self)
```

AST · строки 265–272

```
266 Операция — """The set of templates available for generating the solving skeleton.

    Return:
        return < Result >: Ok - On success.
        solving_templates < [string] >: The set of solving templates.
    """
272 Возвращает self.client.send_command("SubjectCalibrationServices.SubjectSolvingTemplates")
```

<a id="sym-2113749"></a>

## set_subject_solving_template

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 274 · function

```
set_subject_solving_template(self, solving_template)
```

AST · строки 274–286

```
275 Операция — """Set the template for generating the solving skeleton.

    Should be from the set provided by SubjectSolvingTemplates

    Args:
        solving_template < string >: The solving template to use for the next subject calibration.

    Return:
        return < Result >: Ok - On success.
            NotFound - The provided template name is not available.
    """
286 Возвращает self.client.send_command("SubjectCalibrationServices.SetSubjectSolvingTemplate", solving_template)
```

<a id="sym-2113750"></a>

## subject_solving_template

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 288 · function

```
subject_solving_template(self)
```

AST · строки 288–296

```
289 Операция — """The template for generating the solving skeleton.

    Return:
        return < Result >: Ok - On success.
        solving_template < string >: The solving template to use for the next subject calibration.
        solving_template_path < string >: The full path to the template.
    """
296 Возвращает self.client.send_command("SubjectCalibrationServices.SubjectSolvingTemplate")
```

<a id="sym-2113751"></a>

## subject_skins

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 298 · function

```
subject_skins(self)
```

AST · строки 298–305

```
299 Операция — """The set of skins available for generating the solving skeleton.

    Return:
        return < Result >: Ok - On success.
        skins < [string] >: The set of available skins.
    """
305 Возвращает self.client.send_command("SubjectCalibrationServices.SubjectSkins")
```

<a id="sym-2113752"></a>

## set_subject_skin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 307 · function

```
set_subject_skin(self, skin)
```

AST · строки 307–319

```
308 Операция — """Set the skin for generating the solving skeleton.

    Should be from the set provided by SubjectSkins

    Args:
        skin < string >: The skin use for the next subject calibration.

    Return:
        return < Result >: Ok - On success.
            NotFound - The provided skin name is not available.
    """
319 Возвращает self.client.send_command("SubjectCalibrationServices.SetSubjectSkin", skin)
```

<a id="sym-2113753"></a>

## subject_skin

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 321 · function

```
subject_skin(self)
```

AST · строки 321–329

```
322 Операция — """The skin to use for subject calibration.

    Return:
        return < Result >: Ok - On success.
        skin < string >: The skin name to use for the next subject calibration.
        skin_path < string >: The full path to the skin.
    """
329 Возвращает self.client.send_command("SubjectCalibrationServices.SubjectSkin")
```

<a id="sym-2113754"></a>

## add_subject_calibration_settings_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 331 · function

```
add_subject_calibration_settings_changed_callback(self, function)
```

AST · строки 331–333

```
332 Операция — """Callback issued whenever any of the calibration settings changes."""
333 Возвращает self.client.add_callback("SubjectCalibrationServices.SubjectCalibrationSettingsChangedCallback", function)
```

<a id="sym-2113755"></a>

## remove_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_calibration_services.py, строка 335 · function

```
remove_callback(self, callback_id)
```

AST · строки 335–337

```
336 Операция — """remove callback of any type using the id supplied when it was added."""
337 Возвращает self.client.remove_callback(callback_id)
```

<a id="sym-2113756"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 58 · function

```
__init__(self, client)
```

AST · строки 58–60

```
59 Операция — """Initialises SubjectServices with a Client and checks if interface is supported."""
60 Вызывает super(SubjectServices, self).__init__(client)
```

<a id="sym-2113757"></a>

## load_tracking_configuration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 62 · function

```
load_tracking_configuration(self, file_path)
```

AST · строки 62–77

```
63 Операция — """Load a tracking configuration from file.

    This will replace all subjects and smart objects

    Args:
        file_path < string >: Absolute path to a tracking configuration file or other MCP file containing subjects. This path must be accessible from the
            remote host.

    Return:
        return < Result >: Ok - On success.
            FileIOFailure - There was an unexpected error opening or reading the file.
            NotAvailable - The file did not contain a static item index.
            SerialisationFailure - The file is badly formed or contains invalid data.
    """
77 Возвращает self.client.send_command("SubjectServices.LoadTrackingConfiguration", file_path)
```

<a id="sym-2113758"></a>

## save_tracking_configuration

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 79 · function

```
save_tracking_configuration(self, file_path)
```

AST · строки 79–92

```
80 Операция — """Save a tracking configuration to an MCP file.

    This will include all subjects and smart objects

    Args:
        file_path < string >: Absolute path to desired location of tracking configuration file. This path must be accessible from the remote host.

    Return:
        return < Result >: Ok - On success.
            DiskFull - There was insufficient space to save the file.
            FileIOFailure - There was an unexpected error opening or writing the file.
    """
92 Возвращает self.client.send_command("SubjectServices.SaveTrackingConfiguration", file_path)
```

<a id="sym-2113759"></a>

## import_subject

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 94 · function

```
import_subject(self, directory, name, type)
```

AST · строки 94–116

```
95 Операция — """This function is deprecated and will be removed in a future version.

    Please consider using SubjectServices.ImportSubjects instead.
    Import subject from file. If a subject with the same name is already loaded then it will be overwritten. The file path must
    be accessible from the remote host

    Args:
        directory < string >: Absolute path to a directory containing a valid VSK or VSS file matching the subject name.
        name < string >: Name of subject. 'Name.vsk' and 'Name.vss' will be loaded from the supplied directory (if present).
        type < SubjectServices.ESubjectType >: Type of subject.

    Return:
        return < Result >: Ok - On success.
            FileNotFound - If file does not exist.
            NotSupported - Opening the file is not supported by the remote host.
            InvalidType - The FilePath given is a directory not a file.
            NotPermitted - The remote host user does not have permissions to open the file.
            SerialisationFailure - The file is badly formed or contains invalid data.
            AlreadyPresent - A subject with the same name already exists and Overwrite was false.
            FileIOFailure - There was an unexpected error opening the file.
    """
116 Возвращает self.client.send_command("SubjectServices.ImportSubject", directory, name, type)
```

<a id="sym-2113760"></a>

## import_subjects

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 118 · function

```
import_subjects(self, file_paths, overwrite)
```

AST · строки 118–139

```
119 Операция — """Import subjects from files on the remote host.

    Supported file types are vsk, vss and vst.The name of the imported subject will be the name of the file (not including the
    file extension) and the type of the subject is determined automatically.
    If a subject fails to load then import will stop, and the remaining subjects will not be attempted

    Args:
        file_paths < [string] >: List of absolute paths to subject files.
        overwrite < bool >: If a subject with the same name already exists, should it be overwritten.

    Return:
        return < Result >: Ok - On success.
            FileNotFound - If file does not exist.
            NotSupported - Opening the file is not supported by the remote host.
            InvalidType - The file path given is a directory not a file.
            NotPermitted - The remote host user does not have permissions to open the file.
            SerialisationFailure - The file is badly formed or contains invalid data.
            AlreadyPresent - A subject with the same name already exists and Overwrite was false.
            FileIOFailure - There was an unexpected error opening the file.
    """
139 Возвращает self.client.send_command("SubjectServices.ImportSubjects", file_paths, overwrite)
```

<a id="sym-2113761"></a>

## export_subject

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 141 · function

```
export_subject(self, subject_name, directory, overwrite)
```

AST · строки 141–158

```
142 Операция — """Export subject to VSK/VSS files.

    The subject name will be used as the filename, and one file will be created for each subject role with a corresponding extension

    Args:
        subject_name < string >: Name of the subject.
        directory < string >: Absolute path to a directory to save the subject file(s). This path must be accessible from the remote host.
        overwrite < bool >: If any existing files should be overwritten.

    Return:
        return < Result >: Ok - On success.
            AlreadyPresent - A file with the same name already exists and overwriting was not enabled.
            Failed - A file could not be written.
            NotFound - If named subject is not loaded.
            NotSupported - The subject type cannot be exported to VSK/VSS.
    """
158 Возвращает self.client.send_command("SubjectServices.ExportSubject", subject_name, directory, overwrite)
```

<a id="sym-2113762"></a>

## remove_subject

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 160 · function

```
remove_subject(self, name)
```

AST · строки 160–170

```
161 Операция — """Remove a named subject.

    Args:
        name < string >: Name of the subject.

    Return:
        return < Result >: Ok - On success.
            NotFound - If subject was not already loaded.
    """
170 Возвращает self.client.send_command("SubjectServices.RemoveSubject", name)
```

<a id="sym-2113763"></a>

## remove_all_subjects

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 172 · function

```
remove_all_subjects(self)
```

AST · строки 172–179

```
173 Операция — """Remove all subjects.

    Return:
        return < Result >: Ok - On success.
            NotFound - If no subjects were loaded.
    """
179 Возвращает self.client.send_command("SubjectServices.RemoveAllSubjects")
```

<a id="sym-2113764"></a>

## subjects

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 181 · function

```
subjects(self)
```

AST · строки 181–188

```
182 Операция — """Get names of all loaded subjects.

    Return:
        return < Result >: Ok - On success.
        subject_names < [string] >: Names of loaded subjects.
    """
188 Возвращает self.client.send_command("SubjectServices.Subjects")
```

<a id="sym-2113765"></a>

## subject_type

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 190 · function

```
subject_type(self, name)
```

AST · строки 190–201

```
191 Операция — """Determine type of a subject.

    Args:
        name < string >: Name of subject.

    Return:
        return < Result >: Ok - On success.
            NotFound - If named subject is not loaded.
        type < SubjectServices.ESubjectType >: Type of subject.
    """
201 Возвращает self.client.send_command("SubjectServices.SubjectType", name)
```

<a id="sym-2113766"></a>

## subject_roles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 203 · function

```
subject_roles(self, name)
```

AST · строки 203–214

```
204 Операция — """Determine roles supported by a subject.

    Args:
        name < string >: Name of subject.

    Return:
        return < Result >: Ok - On success.
            NotFound - If named subject is not loaded.
        roles < [SubjectServices.ESubjectRole] >: Roles supported by subject.
    """
214 Возвращает self.client.send_command("SubjectServices.SubjectRoles", name)
```

<a id="sym-2113767"></a>

## add_subjects_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 216 · function

```
add_subjects_changed_callback(self, function)
```

AST · строки 216–218

```
217 Операция — """Callback issued whenever the list of loaded subjects has changed."""
218 Возвращает self.client.add_callback("SubjectServices.SubjectsChangedCallback", function)
```

<a id="sym-2113768"></a>

## set_subject_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 220 · function

```
set_subject_enabled(self, subject_name, enable)
```

AST · строки 220–231

```
221 Операция — """Enable or disable a subject.

    Args:
        subject_name < string >: Name of the subject.
        enable < bool >: Enable if true, otherwise disable.

    Return:
        return < Result >: Ok - On success.
            NotFound - If named subject is not loaded.
    """
231 Возвращает self.client.send_command("SubjectServices.SetSubjectEnabled", subject_name, enable)
```

<a id="sym-2113769"></a>

## set_all_subjects_enabled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 233 · function

```
set_all_subjects_enabled(self, enable)
```

AST · строки 233–243

```
234 Операция — """Enable or disable all subjects.

    Args:
        enable < bool >: Enable if true, otherwise disable.

    Return:
        return < Result >: Ok - On success.
            NotFound - If no subjects are loaded.
    """
243 Возвращает self.client.send_command("SubjectServices.SetAllSubjectsEnabled", enable)
```

<a id="sym-2113770"></a>

## enabled_subjects

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 245 · function

```
enabled_subjects(self)
```

AST · строки 245–252

```
246 Операция — """Get names of all enabled subjects.

    Return:
        return < Result >: Ok - On success.
        subject_names < [string] >: Names of enabled subjects.
    """
252 Возвращает self.client.send_command("SubjectServices.EnabledSubjects")
```

<a id="sym-2113771"></a>

## add_enabled_subjects_changed_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 254 · function

```
add_enabled_subjects_changed_callback(self, function)
```

AST · строки 254–260

```
255 Операция — """This function is deprecated and will be removed in a future version.

    Please consider using SubjectServices.SubjectsChangedCallback instead.
    Callback issued whenever the list of subjects enabled has changed
    """
260 Возвращает self.client.add_callback("SubjectServices.EnabledSubjectsChangedCallback", function)
```

<a id="sym-2113772"></a>

## remove_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/interfaces/subject_services.py, строка 262 · function

```
remove_callback(self, callback_id)
```

AST · строки 262–264

```
263 Операция — """remove callback of any type using the id supplied when it was added."""
264 Возвращает self.client.remove_callback(callback_id)
```

<a id="sym-2113773"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/types/timecode135_m_hz.py, строка 51 · function

```
__init__(self)
```

AST · строки 51–61

```
52 Операция — """Initialiser for Timecode135MHz."""
53 Записывает в self.standard значение ETimecodeStandard.ETimecodeNone
54 Записывает в self.hours значение 0
55 Записывает в self.minutes значение 0
56 Записывает в self.seconds значение 0
57 Записывает в self.frames значение 0
58 Записывает в self.user_bits значение 0
59 Записывает в self.days значение 0
60 Записывает в self.tick_remainder значение 0
61 Записывает в self.sub_frame_period значение 0
```

<a id="sym-2113774"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/shogun_live_api/shogun_live_api/types/timecode135_m_hz.py, строка 63 · function

```
__str__(self)
```

AST · строки 63–65

```
64 Операция — """Provide JSON string representation for Timecode135MHz."""
65 Возвращает SchemaServices.write(self)
```

<a id="sym-2113775"></a>

## read_file_contents

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/setup.py, строка 8 · function

```
read_file_contents(file_path)
```

AST · строки 8–15

```
9 Операция — '''Reads the contents of a file returning it as a string.'''
10 Защищённый блок — try
11   В контексте — with open(file_path) as file_
12     Возвращает file_.read()
13   Обработчик исключения — except: #pylint: disable=W0702
14     Операция — print "Failed to read [" + file_path + "]"
15     Возвращает ''
```

<a id="sym-2113776"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 32 · function

```
__init__(self, host="localhost", port=52800, connect_timeout_seconds=10, send_timeout_seconds=60, client_failed_callback=None)
```

AST · строки 32–57

```
33 Операция — """ Initialise with the hostname (or IP address) and port at which the server may be reached.

    Args:
        host <string>: Name or ip address for the server
        port <int>: Server port to connect to.
        client_failed_callback < python function taking a string > : optionally supply a function
            to be called when the client stops or fails
    """
41 Записывает в self.connect_timeout_seconds значение connect_timeout_seconds
42 Записывает в self.send_timeout_seconds значение send_timeout_seconds
43 Записывает в self.socket значение socket.socket(socket.AF_INET, socket.SOCK_STREAM)
44 Вызывает self.socket.setblocking(send_timeout_seconds)
45 Записывает в self.server_endpoint значение (host, port)
46 Записывает в self.version значение None
47 Записывает в self.client_failed_callback значение client_failed_callback
48 Записывает в self.message_id_generator значение 0
49 Записывает в self.callback_id_generator значение 0
50 Записывает в self.pending_messages значение {}
51 Записывает в self.callback_map значение {}
52 Записывает в self.thread значение None
53 Записывает в self.condition значение Condition(Lock())
54 Записывает в self.connected значение False
55 Записывает в self.decoder значение JSONDecoder()
56 Записывает в self._message_generator значение None
57 Вызывает self._connect()
```

<a id="sym-2113777"></a>

## stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 59 · function

```
stop(self)
```

AST · строки 59–70

```
60 Операция — """ Stop the client and close its connection. """
61 В контексте — with self.condition
62   Защищённый блок — try
63     Вызывает self.socket.shutdown(socket.SHUT_RDWR)
64     Вызывает self.socket.close()
65     Обработчик исключения — except socket.error
66       Операция — pass
67   Записывает в self.connected значение False
68   Записывает в thread значение self.thread
69 Если thread
70   Вызывает thread.join()
```

<a id="sym-2113778"></a>

## server_version

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 72 · function

```
server_version(self)
```

AST · строки 72–77

```
73 Операция — """ Get the protocol version of the server.

    Returns:
        A tuple (MajorVersionNumber, MinorVersionNumber) or None if unknown. """
77 Возвращает self.version
```

<a id="sym-2113779"></a>

## check_schemas

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 79 · function

```
check_schemas(self, schema_list)
```

AST · строки 79–84

```
80 Операция — """ Get the server to confirm if it supports the provided schemas.

    returns:
        A list of schema type_names for any of the schemas that are NOT supported"""
84 Возвращает self.send_command("Terminal.CheckSchemas", schema_list)
```

<a id="sym-2113780"></a>

## send_json_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 86 · function

```
send_json_command(self, name, json_arg_string="[]")
```

AST · строки 86–101

```
87 Операция — """ Send a command, providing the arguments as a single JSON string.

    Args:
        name <string>: The remote command name.
        json_arg_string <string>: The command arguments as a JSON string (should be a valid JSON list)

    Returns:
        A result code and a JSON string.  If the result code does not represent an RPC failure then
        the JSON string will contain a valid JSON list containing any additional outputs of the command.

    Raises:
        RPCError if it was not possible to obtain a result from the host application.
    """
100 В контексте — with self.condition
101   Возвращает self._locked_send_command(name, json_arg_string)
```

<a id="sym-2113781"></a>

## send_raw_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 103 · function

```
send_raw_command(self, name, *args)
```

AST · строки 103–124

```
104 Операция — """ Send a command providing a structured list of command inputs but no Schema.

    Args:
        *args <various types>: The command's inputs as python objects

    Returns:
        A tuple containing a Result object and possibly other native python objects resulting
        from a vanilla JSON parse of the function's outputs.

    Raises:
        RPCError if it was not possible to obtain a result from the host application.
    """
116 Защищённый блок — try
117   Записывает в result, reply значение self.send_json_command(name, SchemaServices.write(args))
118   Если result.is_rpc_error()
119     Выбрасывает исключение — raise RPCError(str(result))
120   Записывает в decoder значение JSONDecoder()
121   Записывает в reply_tuple значение (result,) + decoder.raw_decode(reply)
122   Возвращает reply_tuple if len(reply_tuple) != 1 else reply_tuple[0]
123   Обработчик исключения — except ValueError as e
124     Выбрасывает исключение — raise RPCError(str(e))
```

<a id="sym-2113782"></a>

## send_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 126 · function

```
send_command(self, name, *args)
```

AST · строки 126–158

```
127 Операция — """ Send a command by providing the command's name and a structured list of command inputs.

    This function requires that the command's schema has been registered with SchemaServices.
    If the function fails due to RPC mechanics the function will raise an RPCError.

    Args:
        schema < Schema >: The command's schema (see schema.Schema).
        *args <various types>: The command's inputs as python objects

    Returns:
        A tuple of command outputs. The first element of this tuple is the command's return value if any.

    Raises:
        RPCError if it was not possible to obtain a result from the host application.
    """
142 В контексте — with self.condition
143   Если not self.connected
144     Выбрасывает исключение — raise RPCError(str(Result.RPCNotConnected))
145   Записывает в schema значение SchemaServices.schema(name)
146   Если schema is None
147     Выбрасывает исключение — raise RPCError(name + "Schema is not registered with SchemaServices")
148   Защищённый блок — try
149     Записывает в result, reply значение self._locked_send_command(name, SchemaServices.write(args))
150     Если result.is_rpc_error()
151       Выбрасывает исключение — raise RPCError(str(result))
152     Если schema.sub_schemas and schema.sub_schemas[0][1].role == Schema.Role.EResult
153       Записывает в reply_tuple значение (result,) + SchemaServices.read(reply, schema)
154     Иначе
155       Записывает в reply_tuple значение SchemaServices.read(reply, schema)
156     Возвращает reply_tuple if len(reply_tuple) != 1 else reply_tuple[0]
157     Обработчик исключения — except ValueError as e
158       Выбрасывает исключение — raise RPCError(str(e))
```

<a id="sym-2113783"></a>

## add_schema_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 160 · function

```
add_schema_callback(self, callback_name, function, schema)
```

AST · строки 160–190

```
161 Операция — """ Add a callback, specifying the callback's schema if any.

    Warning: Callbacks are called directly from within the client's receive thread. Therefore it is
    not safe to call client commands from within callback functions.

    Args:
        callback_name < string >: The name of the callback.
        function < python function >: The function to call when the callback is invoked. The function should
            take arguments that correspond to the callback's schema.
        schema < Schema >: The callback's schema or 'None'. If 'None' then the 'function' should
            take only a single argument that is the JSON string of the callback arguments. Note that
            add_schema_callback() does not attempt validate the callback's schema with the server. Use
            check_schemas() for this. Incorrect schemas will result in the callback function not being invoked.

    Returns:
        A result code and a callback id that can be used to remove the callback.
    """
178 Записывает в result значение Result.Ok
179 Записывает в callback_id значение 0
180 В контексте — with self.condition
181   Обновляет self.callback_id_generator операцией += с 1
182   Если callback_name not in self.callback_map
183     Записывает в result, _reply значение self._locked_send_command("Terminal.EnableCallback", "[\"" + callback_name + "\",true]")
184     Если result
185       Записывает в callback_id значение self.callback_id_generator
186       Записывает в self.callback_map[callback_name] значение [(callback_id, schema, function)]
187   Иначе
188     Записывает в callback_id значение self.callback_id_generator
189     Вызывает self.callback_map[callback_name].append((callback_id, schema, function))
190   Возвращает result, (callback_name, callback_id)
```

<a id="sym-2113784"></a>

## add_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 192 · function

```
add_callback(self, callback_name, function)
```

AST · строки 192–212

```
193 Операция — """ Add a callback.

    The callback's schema must have deen registered with SchemaServices.
    Warning: Callbacks are called directly from within the client's receive thread. Therefore it is
    not safe to call client commands from within callback functions.

    Args:
        callback_name < string >: The name of the callback (whose schema has been registered with SchemaServices. 
            Note that add_schema_callback() does not attempt validate the callback's schema with the server. Use
            check_schemas() for this. Incorrect schemas will result in the callback function not being invoked.
        function < python function >: The function to call when the callback is invoked. The function should
            take arguments that correspond to the callback's schema.

    Returns:
        A result code, and a callback id that can be used to remove the callback or None if the callback could not be added.
    """
209 Записывает в schema значение SchemaServices.schema(callback_name)
210 Если schema is None
211   Возвращает Result.NotFound, None
212 Возвращает self.add_schema_callback(callback_name, function, schema)
```

<a id="sym-2113785"></a>

## remove_callback

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 214 · function

```
remove_callback(self, callback_id)
```

AST · строки 214–234

```
215 Операция — """ Remove a callback.

    Args:
        callback_id < int >: A non-zero callback Id returned from a successfull call to add_callback().

    Returns:
        A result code that indicated success if the callback was removed
    """
223 В контексте — with self.condition
224   Записывает в callback_entries значение self.callback_map.get(callback_id[0], None)
225   Если callback_entries is None
226     Возвращает Result.NotFound
227   Записывает в callback_entry значение next((x for x in callback_entries if x[0] == callback_id[1]), None)
228   Если not callback_entry
229     Возвращает Result.NotFound
230   Вызывает callback_entries.remove(callback_entry)
231   Если not callback_entries
232     Вызывает self._locked_send_command("Terminal.EnableCallback", "[\"" + callback_id[0] + "\",false]")
233     Вызывает self.callback_map.pop(callback_id[0])
234   Возвращает Result.Ok
```

<a id="sym-2113786"></a>

## __enter__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 236 · function

```
__enter__(self)
```

AST · строки 236–237

```
237 Возвращает self
```

<a id="sym-2113787"></a>

## __exit__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 239 · function

```
__exit__(self, type, value, traceback)
```

AST · строки 239–240

```
240 Вызывает self.stop()
```

<a id="sym-2113788"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 242 · function

```
_connect(self)
```

AST · строки 242–262

```
243 Операция — """ Called by__init__ to connect to server """
244 Записывает в deadline_time значение datetime.now() + timedelta(seconds=self.connect_timeout_seconds)
245 Если self.socket.connect_ex(self.server_endpoint) == 0
246   В контексте — with self.condition
247     Записывает в self.connected значение True
248     Записывает в self._message_generator значение self._read_message()
249     Записывает в self.thread значение Thread()
250     Записывает в self.thread.run значение self._read_loop
251     Вызывает self.thread.setDaemon(True)
252     Вызывает self.thread.start()
253     Цикл с условием — while self.connected and (self.version is None) and datetime.now() < deadline_time
254       Вызывает self.condition.wait((deadline_time - datetime.now()).total_seconds())
255     Если not self.version
256       Записывает в self.connected значение False
257       Если self.client_failed_callback
258         Вызывает self.client_failed_callback("Failed to receive server version")
259         Записывает в self.client_failed_callback значение None
260 Иначе, если self.client_failed_callback
261   Вызывает self.client_failed_callback("Failed to connect to server")
262   Записывает в self.client_failed_callback значение None
```

<a id="sym-2113789"></a>

## _locked_send_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 264 · function

```
_locked_send_command(self, name, payload)
```

AST · строки 264–282

```
265 Операция — """ Sends a command using a command name and a json string argument payload. """
266 Если not self.connected
267   Возвращает Result.RPCNotConnected, ""
268 Записывает в deadline_time значение datetime.now() + timedelta(seconds=self.send_timeout_seconds)
269 Обновляет self.message_id_generator операцией += с 1
270 Записывает в message_id значение self.message_id_generator
271 Записывает в message значение "[\"" + name + "\"," + str(message_id) + "]" + payload + "\00"
272 Записывает в self.pending_messages[message_id] значение (None, "")
273 Вызывает self.socket.send(message.encode())
274 Цикл с условием — while datetime.now() < deadline_time
275   Записывает в pending_message значение self.pending_messages.get(message_id, None)
276   Если pending_message is None
277     Возвращает Result.RPCFailed, ""
278   Если pending_message[0] is not None
279     Вызывает self.pending_messages.pop(message_id)
280     Возвращает pending_message
281   Вызывает self.condition.wait((deadline_time - datetime.now()).total_seconds())
282 Возвращает Result.RPCFailed, "Send command timed out waiting for a response"
```

<a id="sym-2113790"></a>

## _read_message

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 284 · function

```
_read_message(self)
```

AST · строки 284–313

```
285 Операция — """ Receives a message from the server or raises an RPCError.

    Returns:
        A header list and a json string payload.
    """
290 Записывает в decoder значение JSONDecoder()
291 Записывает в text_buffer значение ""
292 Цикл с условием — while True
293   Защищённый блок — try
294     Записывает в read_chunk значение self.socket.recv(8192)
295     Обработчик исключения — except socket.error
296       Записывает в read_chunk значение None
297   Если not read_chunk
298     Выбрасывает исключение — raise RPCError("Connection Lost")
299   Записывает в cmd_start значение 0
300   Записывает в cmd_end значение read_chunk.find(b"\00")
301   Цикл с условием — while cmd_end != -1
302     Записывает в output значение text_buffer + read_chunk[cmd_start:cmd_end].decode('utf8')
303     Записывает в text_buffer значение ""
304     Защищённый блок — try
305       Записывает в header, payload_index значение decoder.raw_decode(output, 0)
306       Если len(header) < 1 or len(header) > 2
307         Выбрасывает исключение — raise RPCError("Received invalid message header from server")
308       Передаёт управление итератору — yield header, output[payload_index:]
309       Обработчик исключения — except ValueError
310         Выбрасывает исключение — raise RPCError("Received invalid message from server")
311     Записывает в cmd_start значение cmd_end + 1
312     Записывает в cmd_end значение read_chunk.find(b"\00", cmd_start)
313   Обновляет text_buffer операцией += с read_chunk[cmd_start:].decode('utf8')
```

<a id="sym-2113791"></a>

## _read_server_version

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 315 · function

```
_read_server_version(self)
```

AST · строки 315–329

```
316 Операция — """ Receives and validates the server protocol version. """
317 Записывает в header, json_message значение next(self._message_generator)
318 В контексте — with self.condition
319   Если header is None or header[0] != "ViconTerminal"
320     Выбрасывает исключение — raise RPCError("Server endpoint was not a ViconTerminal")
321   Защищённый блок — try
322     Записывает в decoded, _index значение self.decoder.raw_decode(json_message, 0)
323     Если len(decoded) == 2 and isinstance(decoded[0], int) and isinstance(decoded[1], int)
324       Записывает в self.version значение (decoded[0], decoded[1])
325       Вызывает self.condition.notify_all()
326       Завершает вызов без значения
327     Обработчик исключения — except ValueError
328       Операция — pass
329   Выбрасывает исключение — raise RPCError("Could not interpret ViconTerminal version from server")
```

<a id="sym-2113792"></a>

## _read_loop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/client.py, строка 331 · function

```
_read_loop(self)
```

AST · строки 331–371

```
332 Операция — """ Receives replies and callbacks from the Server until a failure is encountered. """
333 Защищённый блок — try
334   Вызывает self._read_server_version()
335   Цикл с условием — while True
336     Записывает в header, json_message значение next(self._message_generator)
337     Если len(header) == 2
338       Записывает в command_id значение header[0]
339       Записывает в result значение Result(header[1])
340       В контексте — with self.condition
341         Если command_id in self.pending_messages
342           Если result.is_rpc_error()
343             Записывает в self.pending_messages[command_id] значение (result, None)
344           Иначе
345             Записывает в self.pending_messages[command_id] значение (result, json_message)
346           Вызывает self.condition.notify_all()
347     Иначе, если len(header) == 1
348       В контексте — with self.condition
349         Записывает в callback_name значение header[0]
350         Записывает в callback_entries значение self.callback_map.get(callback_name, [])
351       Цикл — for callback_entry in callback_entries: # decode json callback if we have a schema
353         Если callback_entry[1] is not None
354           Защищённый блок — try
355             Записывает в arg_tuple значение SchemaServices.read(json_message, callback_entry[1])
356             Вызывает callback_entry[2](*arg_tuple)
357             Обработчик исключения — except Exception as e: # if the user callback raises, we want to provide the stack trace so they can debug
359               Выбрасывает исключение — raise RPCError('User callback raised exception: ' + traceback.format_exc())
361         Иначе
362           Вызывает callback_entry[2](json_message)
364   Обработчик исключения — except RPCError as e: # when connection fails we complete all pending messages
366     В контексте — with self.condition
367       Вызывает self.pending_messages.clear()
368       Записывает в self.connected значение False
369       Вызывает self.condition.notify_all()
370       Если self.client_failed_callback
371         Вызывает self.client_failed_callback(str(e))
```

<a id="sym-2113793"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 12 · function

```
__init__(self, code=ERROR_FLAG)
```

AST · строки 12–13

```
13 Записывает в self.code значение code
```

<a id="sym-2113794"></a>

## __bool__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 15 · function

```
__bool__(self)
```

AST · строки 15–16

```
16 Возвращает (self.code & self.ERROR_FLAG) == 0
```

<a id="sym-2113795"></a>

## __eq__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 19 · function

```
__eq__(self, other)
```

AST · строки 19–20

```
20 Возвращает self.code == other.code
```

<a id="sym-2113796"></a>

## __ne__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 22 · function

```
__ne__(self, other)
```

AST · строки 22–23

```
23 Возвращает not self == other
```

<a id="sym-2113797"></a>

## __repr__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 25 · function

```
__repr__(self)
```

AST · строки 25–30

```
26 Защищённый блок — try
27   Записывает в description значение self.code_map[self.code]
28   Возвращает "Result." + description.split(':')[0]
29   Обработчик исключения — except KeyError
30     Возвращает object.__repr__(self)
```

<a id="sym-2113798"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 32 · function

```
__str__(self)
```

AST · строки 32–33

```
33 Возвращает self.code_map.get(self.code, "Invalid error code!")
```

<a id="sym-2113799"></a>

## is_rpc_error

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 35 · function

```
is_rpc_error(self)
```

AST · строки 35–37

```
36 Операция — """Returns true if the result indicates a Remote Procedure Call error."""
37 Возвращает (self.code & self.CATEGORY_MASK) == self.RPC_CATEGORY
```

<a id="sym-2113800"></a>

## add_code

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/result.py, строка 40 · function

```
add_code(cls, message, code=None)
```

AST · строки 40–45

```
41 Операция — """Registers a code value and description."""
42 Если code is None
43   Записывает в code значение next(reversed(cls.code_map)) + 1
44 Записывает в cls.code_map[code] значение message
45 Возвращает Result(code)
```

<a id="sym-2113801"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 121 · function

```
__init__(self, type=Type.EVoid, type_name="", enum_values=[])
```

AST · строки 121–129

```
122 Записывает в self.type значение type
123 Записывает в self.role значение self.Role.EValue
124 Записывает в self.detail значение 0
125 Записывает в self.count значение 0
126 Записывает в self.type_name значение type_name
127 Записывает в self.enum_values значение enum_values
128 Записывает в self.sub_schemas значение []
129 Записывает в self.docs значение []
```

<a id="sym-2113802"></a>

## __eq__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 131 · function

```
__eq__(self, other)
```

AST · строки 131–132

```
132 Возвращает self.__dict__ == other.__dict__
```

<a id="sym-2113803"></a>

## make_result

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 135 · function

```
make_result(cls)
```

AST · строки 135–139

```
136 Операция — """Helper function to programatically create a Schema representing a result code."""
137 Записывает в schema значение cls(cls.Type.EInt32)
138 Записывает в schema.role значение cls.Role.EResult
139 Возвращает schema
```

<a id="sym-2113804"></a>

## make_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 142 · function

```
make_list(cls, sub_schema)
```

AST · строки 142–146

```
143 Операция — """Helper function to programatically create a Schema representing a list of some sub_schema type."""
144 Записывает в schema значение cls(cls.Type.EList, "")
145 Записывает в schema.sub_schemas значение [("", sub_schema)]
146 Возвращает schema
```

<a id="sym-2113805"></a>

## make_tuple

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 149 · function

```
make_tuple(cls, *sub_schemas)
```

AST · строки 149–153

```
150 Операция — """Helper function to programatically create a Schema representing a type of some sub_schema types."""
151 Записывает в schema значение cls(cls.Type.ETuple, "")
152 Записывает в schema.sub_schemas значение [("", sub_schema) for sub_schema in sub_schemas]
153 Возвращает schema
```

<a id="sym-2113806"></a>

## make_ref

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 156 · function

```
make_ref(cls, name)
```

AST · строки 156–158

```
157 Операция — """Helper function to programatically create a ref Schema."""
158 Возвращает cls(cls.Type.ERef, name)
```

<a id="sym-2113807"></a>

## make_function

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 161 · function

```
make_function(cls, function_name, return_schema)
```

AST · строки 161–168

```
162 Операция — """Helper function to programatically create a function Schema with some return value schema."""
163 Записывает в schema значение cls(cls.Type.ENamedTuple, function_name)
164 Записывает в schema.role значение cls.Role.EFunction
165 Записывает в schema.sub_schemas значение [("Return", return_schema)]
166 Если schema.sub_schemas[-1][1].role != cls.Role.EResult
167   Записывает в schema.sub_schemas[-1][1].role значение cls.Role.EReturn
168 Возвращает schema
```

<a id="sym-2113808"></a>

## make_class

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 171 · function

```
make_class(cls, name)
```

AST · строки 171–174

```
172 Операция — """Helper function to programatically create a Schema for a named class."""
173 Записывает в schema значение cls(cls.Type.ENamedTuple, name)
174 Возвращает schema
```

<a id="sym-2113809"></a>

## add_input

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 176 · function

```
add_input(self, name, schema)
```

AST · строки 176–180

```
177 Операция — """Helper function to programatically add an input Schema to a function or callback Schema."""
178 Вызывает self.sub_schemas.append((name, schema))
179 Записывает в self.sub_schemas[-1][1].role значение self.Role.EInput
180 Возвращает self
```

<a id="sym-2113810"></a>

## add_output

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 182 · function

```
add_output(self, name, schema)
```

AST · строки 182–186

```
183 Операция — """Helper function to programatically add an output Schema to a function Schema."""
184 Вызывает self.sub_schemas.append((name, schema))
185 Записывает в self.sub_schemas[-1][1].role значение self.Role.EOutput
186 Возвращает self
```

<a id="sym-2113811"></a>

## add_member

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 188 · function

```
add_member(self, name, schema)
```

AST · строки 188–191

```
189 Операция — """Helper function to programatically add a member Schema to a class Schema."""
190 Вызывает self.sub_schemas.append((name, schema))
191 Возвращает self
```

<a id="sym-2113812"></a>

## register_schema

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 214 · function

```
register_schema(cls, class_type, schema)
```

AST · строки 214–231

```
215 Операция — """Register a schema with SchemaServices."""
216 Если schema.type_name == ""
217   Завершает вызов без значения
218 Если schema.type_name in cls.schema_records
219   Если cls.schema_records[schema.type_name].schema != schema
220     Выбрасывает исключение — raise RuntimeError("Conflicting schemas detected for " + schema.type_name)
221   Завершает вызов без значения
223 Если schema.role == Schema.Role.EValue
224   Записывает в class_type._registered_type_name значение schema.type_name
225 Записывает в name_pairs значение []
226 Если schema.type == Schema.Type.ENamedTuple
227   Цикл — for sub_schema in schema.sub_schemas
228     Записывает в pythonic_name значение re.sub('(.)([A-Z][a-z]+)', r'\1_\2', sub_schema[0])
229     Записывает в pythonic_name значение re.sub('([a-z0-9])([A-Z])', r'\1_\2', pythonic_name).lower()
230     Вызывает name_pairs.append((sub_schema[0], pythonic_name))
231 Записывает в cls.schema_records[schema.type_name] значение cls.SchemaRecord(schema, OrderedDict(name_pairs), class_type)
```

<a id="sym-2113813"></a>

## register_json_schema

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 234 · function

```
register_json_schema(cls, class_type, json_schema)
```

AST · строки 234–236

```
235 Операция — """Register a schema with SchemaServices by providing its JSON representation."""
236 Вызывает cls.register_schema(class_type, cls.read(json_schema, cls.schema_records["Schema"].schema))
```

<a id="sym-2113814"></a>

## deregister_schema

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 239 · function

```
deregister_schema(cls, schema_type_name)
```

AST · строки 239–241

```
240 Операция — """Deregister schema from SchemaServices."""
241 Вызывает cls.schema_records.pop(schema_type_name)
```

<a id="sym-2113815"></a>

## schema_record

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 244 · function

```
schema_record(cls, type_name)
```

AST · строки 244–246

```
245 Операция — """ Returns the schema record for the named type or function"""
246 Возвращает cls.schema_records.get(type_name, None)
```

<a id="sym-2113816"></a>

## schema

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 249 · function

```
schema(cls, type_name)
```

AST · строки 249–254

```
250 Операция — """ Returns the schema record for the named type or function"""
251 Записывает в record значение cls.schema_records.get(type_name, None)
252 Если record
253   Возвращает record.schema
254 Возвращает None
```

<a id="sym-2113817"></a>

## interface_schemas

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 257 · function

```
interface_schemas(cls, interface_name)
```

AST · строки 257–276

```
258 Операция — """ Returns the complete list of schemas required by the specified class interface"""
260 Вложенное определение — def recurse_schemas(schema, schema_dict):
272 Записывает в interface_schemas значение [named_record[1].schema for named_record in cls.schema_records.items() if named_record[0].startswith(interface_name + ".")]
273 Записывает в schema_dict значение OrderedDict()
274 Цикл — for schema in interface_schemas
275   Вызывает recurse_schemas(schema, schema_dict)
276 Возвращает [entry[1] for entry in schema_dict.items()]
```

<a id="sym-2113818"></a>

## interface_schemas::recurse_schemas

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 260 · function

```
interface_schemas::recurse_schemas(schema, schema_dict)
```

AST · строки 260–270

```
261 Операция — """Recursively add all sub-schemas to dictionary ordered by the schema type name."""
262 Если schema.type_name != ""
263   Если schema.type == Schema.Type.ERef
264     Записывает в record значение cls.schema_record(schema.type_name)
265     Если record is None
266       Выбрасывает исключение — raise RuntimeError("Interface uses unknown schema " + schema.type_name)
267     Записывает в schema значение record.schema
268 Цикл — for sub_schema_entry in schema.sub_schemas
269   Вызывает recurse_schemas(sub_schema_entry[1], schema_dict)
270 Записывает в schema_dict[schema.type_name] значение schema
```

<a id="sym-2113819"></a>

## write

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 279 · function

```
write(cls, obj, mode=JSONMode.Small, pretty=False)
```

AST · строки 279–304

```
280 Операция — """Serialise a python object to JSON"""
281 Вложенное определение — def encoder(obj):
302 Если pretty
303   Возвращает dumps(obj, default=encoder, indent=4, separators=(',', ': '), ensure_ascii=False)
304 Возвращает dumps(obj, default=encoder, ensure_ascii=False)
```

<a id="sym-2113820"></a>

## write::encoder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 281 · function

```
write::encoder(obj)
```

AST · строки 281–300

```
282 Операция — """JSON encoder implementation."""
283 Если isinstance(obj, Enum)
284   Возвращает obj.name[1:]
285 Если isinstance(obj, Result)
286   Возвращает obj.code
287 Записывает в json_writable_value значение None
288 Если hasattr(obj, "_registered_type_name")
289   Записывает в record значение cls.schema_records.get(obj._registered_type_name, None)
290   Если record
291     Если mode == cls.JSONMode.Small
292       Записывает в json_writable_value значение [getattr(obj, x[1]) for x in record.pythonic_names.items()]
293     Иначе, если mode == cls.JSONMode.Friendly
294       Записывает в json_writable_value значение OrderedDict([(x[0], getattr(obj, x[1])) for x in record.pythonic_names.iteritems()])
295     Иначе, если mode == cls.JSONMode.FriendlyNoDefaults
296       Записывает в default значение obj.__class__()
297       Записывает в json_writable_value значение OrderedDict([(x[0], getattr(obj, x[1])) for x in record.pythonic_names.iteritems() if getattr(obj, x[1]) != getattr(default, x[1])])
298   Если json_writable_value
299     Возвращает json_writable_value
300 Возвращает JSONEncoder.default(cls, obj)
```

<a id="sym-2113821"></a>

## read

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 307 · function

```
read(cls, input_string, schema, index=0)
```

AST · строки 307–389

```
308 Операция — """Deserialise an input JSONString to a python object"""
309 Записывает в decoder значение JSONDecoder()
310 Записывает в decoded, index значение decoder.raw_decode(input_string, index)
312 Вложенное определение — def decode(input, schema):
389 Возвращает decode(decoded, schema)
```

<a id="sym-2113822"></a>

## read::decode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/schema.py, строка 312 · function

```
read::decode(input, schema)
```

AST · строки 312–387

```
314 Если schema.role == Schema.Role.EResult
315   Если not isinstance(input, int)
316     Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as a result code")
317   Возвращает Result(input)
320 Если schema.role == Schema.Role.EFunction
321   Записывает в output_schemas значение [s[1] for s in schema.sub_schemas if (s[1].role is Schema.Role.EReturn) or (s[1].role is Schema.Role.EOutput)]
322   Возвращает tuple(decode(element[0], element[1]) for element in zip(input, output_schemas))
325 Если schema.role == Schema.Role.ECallback
326   Если len(input) != len(schema.sub_schemas)
327     Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as callback parameter tuple of length " + str(len(schema.sub_schemas)))
328   Возвращает tuple(decode(element[0], element[1][1]) for element in zip(input, schema.sub_schemas))
330 Если schema.type == Schema.Type.EVoid
331   Возвращает None
333 Если schema.type == Schema.Type.EBool
334   Если isinstance(input, bool)
335     Возвращает input
336   Если isinstance(input, int)
337     Возвращает False if input == 0 else True
338   Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as " + schema.type.name)
340 Если schema.type.value >= Schema.Type.EInt8.value and schema.type.value <= Schema.Type.EFloat64.value
341   Если not isinstance(input, numbers.Number)
342     Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as " + schema.type.name)
343   Возвращает input
345 Если schema.type == Schema.Type.EString
346   Если not isinstance(input, string_types)
347     Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as " + schema.type.name)
348   Возвращает input
350 Если schema.type == Schema.Type.EArray
351   Если len(input) != schema.count
352     Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as array of length " + schema.count)
353   Возвращает tuple(decode(element, schema.sub_schemas[0][1]) for element in input)
355 Если schema.type == Schema.Type.EList
356   Возвращает [decode(element, schema.sub_schemas[0][1]) for element in input]
358 Если schema.type == Schema.Type.ETuple
359   Если len(input) != len(schema.sub_schemas)
360     Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as tuple of length " + str(len(schema.sub_schemas)))
361   Возвращает tuple(decode(element[0], element[1][1]) for element in zip(input, schema.sub_schemas))
363 Если schema.type == Schema.Type.ENamedTuple
364   Записывает в record значение cls.schema_records.get(schema.type_name, None)
365   Если not record
366     Выбрасывает исключение — raise ValueError("Could not interpret unknown type " + schema.type_name)
367   Записывает в output значение record.object()
368   Если isinstance(input, dict)
369     Цикл — for names, sub_schema in zip(record.pythonic_names.items(), schema.sub_schemas)
370       Записывает в input_element значение input.get(names[0], None)
371       Если input_element
372         Вызывает setattr(output, names[1], decode(input_element, sub_schema[1]))
373   Иначе
374     Если len(input) != len(record.pythonic_names)
375       Выбрасывает исключение — raise ValueError("Could not interpret " + str(input) + " as class with " + str(len(record.pythonic_names)) + " members")
376     Цикл — for input_element, names, sub_schema in zip(input, record.pythonic_names.items(), schema.sub_schemas)
377       Вызывает setattr(output, names[1], decode(input_element, sub_schema[1]))
378   Возвращает output
380 Если schema.type.value >= Schema.Type.EEnum8.value and schema.type.value <= Schema.Type.EEnum32.value
381   Записывает в record значение cls.schema_records.get(schema.type_name, None)
382   Если not record
383     Выбрасывает исключение — raise ValueError("Could not read unregistered enum type " + str(input))
384   Возвращает record.object["E" + input]
386 Если schema.type == Schema.Type.ERef
387   Возвращает decode(input, cls.schema_records[schema.type_name].schema)
```

<a id="sym-2113823"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/terminal_services.py, строка 6 · function

```
__init__(self, client)
```

AST · строки 6–8

```
7 Операция — """Initialises TerminalServices with a Client and checks if interface is supported."""
8 Вызывает super(TerminalServices, self).__init__(client)
```

<a id="sym-2113824"></a>

## application_information

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/terminal_services.py, строка 10 · function

```
application_information(self)
```

AST · строки 10–20

```
11 Операция — """Get information about the application running the Vicon Core API server.

    Return:
        return < Result >: Ok - On success.
        name < string >: Application name.
        version < string >: Application version.
        changeset < string >: Application changeset.
    """
19 Записывает в result, args, _ значение self.client.send_raw_command("Terminal.AppInfo")
20 Возвращает result, args[0], args[1], args[2]
```

<a id="sym-2113825"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/vicon_interface.py, строка 8 · function

```
__init__(self, client)
```

AST · строки 8–10

```
9 Записывает в self.client значение client
10 Записывает в self.unsupported значение self.client.check_schemas(SchemaServices.interface_schemas(self.__class__.__name__))
```

<a id="sym-2113826"></a>

## call

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/shogun/thirdparty/vicon_core_api/vicon_core_api/vicon_interface.py, строка 12 · function

```
call(self, function_name, *args)
```

AST · строки 12–16

```
13 Операция — """Call the named function on the Live API terminal with the given arguments."""
14 Если function_name in self.unsupported
15   Выбрасывает исключение — raise RuntimeError(str(Result.RPCUnknown))
16 Возвращает self.client.send_command(function_name, *args)
```

<a id="sym-2113827"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 15 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 15–24

```
16 Вызывает super().__init__(name, address, **kwargs)
18 Записывает в self.user_name значение 'guest'
19 Записывает в self.password значение 'guest'
21 Записывает в self._interval значение 0.1
22 Записывает в self._timeout значение 4
24 Записывает в self.repeat_function значение None
```

<a id="sym-2113828"></a>

## connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 26 · function

```
connect(self)
```

AST · строки 26–38

```
27 Если not self._send_command('tmcode')
28   Вызывает self.device_qt_handler.signal_device_connect_failed.emit(self)
29   Завершает вызов без значения
31 Записывает в self.status значение DeviceStatus.READY
34 Вызывает self._send_command('setsetting/FileNameFormat=Scene-Take')
36 Вызывает self.set_reel(utils.date_to_string(datetime.date.today()))
38 Вызывает self.set_record_mode()
```

<a id="sym-2113829"></a>

## disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 40 · function

```
disconnect(self)
```

AST · строки 40–41

```
41 Записывает в self.status значение DeviceStatus.DISCONNECTED
```

<a id="sym-2113830"></a>

## set_reel

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 43 · function

```
set_reel(self, value)
```

AST · строки 43–44

```
44 Вызывает self._send_command(f'setsetting/ReelName={value}')
```

<a id="sym-2113831"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 46 · function

```
set_slate(self, value)
```

AST · строки 46–47

```
47 Вызывает self._send_command(f'setsetting/SceneName={value}')
```

<a id="sym-2113832"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 49 · function

```
set_take(self, value)
```

AST · строки 49–50

```
50 Вызывает self._send_command(f'setsetting/TakeNumber={value}')
```

<a id="sym-2113833"></a>

## _send_command

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 52 · function

```
_send_command(self, command)
```

AST · строки 52–65

```
53 Защищённый блок — try
54   Операция — import requests
55   Операция — from requests.auth import HTTPDigestAuth
56   Записывает в command значение f'http://{self.address}/sounddevices/{command}'
57   Записывает в response значение requests.get(command, auth=HTTPDigestAuth(self.user_name, self.password), timeout=3)
58   Возвращает response.content.decode('utf-8')
59   Обработчик исключения — except ModuleNotFoundError
60     Вызывает LOGGER.error(e)
62   Обработчик исключения — except requests.exceptions.ConnectionError
63     Вызывает self.device_qt_handler.signal_device_connect_failed.emit(self)
64   Обработчик исключения — except requests.exceptions.Timeout as e
65     Вызывает LOGGER.error(e)
```

<a id="sym-2113834"></a>

## record_start

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 67 · function

```
record_start(self, slate, take, description)
```

AST · строки 67–88

```
68 Если self.is_disconnected or not self.is_recording_device
69   Завершает вызов без значения
72 Вызывает self.set_reel(utils.date_to_string(datetime.date.today()))
73 Вызывает self.set_slate(slate)
74 Вызывает self.set_take(take)
77 Записывает в self.device_recording значение recording.DeviceRecording()
78 Записывает в self.device_recording.device_name значение self.name
79 Записывает в self.device_recording.device_type значение self.device_type
81 Если self.repeat_function
82   Вызывает self.repeat_function.stop()
83   Записывает в self.repeat_function значение None
86 Записывает в self.repeat_function значение utils.RepeatFunction(self._interval, self._timeout, self.record)
87 Вызывает self.repeat_function.add_finish_callback(self.record_start_confirm, self.timecode())
88 Вызывает self.repeat_function.start(results_function=lambda results: results == 'rec')
```

<a id="sym-2113835"></a>

## record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 90 · function

```
record_stop(self)
```

AST · строки 90–98

```
92 Если self.repeat_function
93   Вызывает self.repeat_function.stop()
94   Записывает в self.repeat_function значение None
96 Записывает в self.repeat_function значение utils.RepeatFunction(self._interval, self._timeout, self.stop)
97 Вызывает self.repeat_function.add_finish_callback(self.record_stop_confirm, self.timecode())
98 Вызывает self.repeat_function.start(results_function=lambda results: results == 'stop')
```

<a id="sym-2113836"></a>

## record_stop_confirm

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 100 · function

```
record_stop_confirm(self, timecode, paths=None)
```

AST · строки 100–123

```
101 Защищённый блок — try
102   Записывает в results значение self._send_command('invoke/RemoteApi/currentRecordTake()')
103   Записывает в path значение json.loads(results)['String']
105   Записывает в corrected_path значение path
106   Цикл — for i in range(1,5)
107     Записывает в corrected_path значение corrected_path.replace(f'/HD{i}/', f'/Drive_{i}/')
109   Записывает в results значение json.loads(self._send_command(f'filedetails{path}'))
110   Записывает в self.device_recording.timecode_in значение results['FileDetails']['timecodeStart']
111   Записывает в self.device_recording.timecode_out значение timecode
112   Записывает в self.device_recording.duration значение results['FileDetails']['duration']
114   Записывает в self.device_recording.paths значение [corrected_path]
115   Записывает в self.device_recording.status значение recording.RecordingStatus.ON_DEVICE
116   Обработчик исключения — except Exception as e
117     Вызывает LOGGER.error(f'{self.name}: record_stop_confirm error - {e}')
119 Если self.repeat_function
120   Вызывает self.repeat_function.stop()
121   Записывает в self.repeat_function значение None
123 Записывает в self.status значение DeviceStatus.READY
```

<a id="sym-2113837"></a>

## timecode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 125 · function

```
timecode(self)
```

AST · строки 125–126

```
126 Возвращает self._send_command('tmcode')
```

<a id="sym-2113838"></a>

## stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 128 · function

```
stop(self)
```

AST · строки 128–130

```
129 Вызывает self._send_command('settransport/stop')
130 Возвращает self.__transport_state()
```

<a id="sym-2113839"></a>

## record

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 132 · function

```
record(self)
```

AST · строки 132–134

```
133 Вызывает self._send_command('settransport/rec')
134 Возвращает self.__transport_state()
```

<a id="sym-2113840"></a>

## __transport_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 136 · function

```
__transport_state(self)
```

AST · строки 136–142

```
137 Записывает в result значение self._send_command('transport')
139 Защищённый блок — try
140   Возвращает json.loads(result)['Transport']
141   Обработчик исключения — except
142     Возвращает None
```

<a id="sym-2113841"></a>

## set_record_mode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 144 · function

```
set_record_mode(self)
```

AST · строки 144–146

```
145 Цикл — for i in range(1,5)
146   Вызывает self._send_command(f'setsetting/RecordToDrive{i}=Record')
```

<a id="sym-2113842"></a>

## set_transport_mode

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 148 · function

```
set_transport_mode(self)
```

AST · строки 148–149

```
149 Операция — pass
```

<a id="sym-2113843"></a>

## transport_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 151 · function

```
transport_file(self, device_path, output_dir)
```

AST · строки 151–162

```
153 Цикл — for i in range(1,5)
154   Вызывает self._send_command(f'setsetting/RecordToDrive{i}=Ethernet%20File%20Transfer')
155 Операция — r'''
    f'net use * \\\\{self.address} /user:{self.user_name} {self.password}'
    robocopy.exe "W:\wwwroot\MyProject" "\\192.168.0.1\Share\wwwroot\MyProject" *.* /E /XO /XD "App_Data/Search" "*.svn" /XF "sitefinity.log" "Thumbs.db" /NDL /NC /NP
    net use * /delete /yes

    import os
    os.system('ls -l')
    '''
```

<a id="sym-2113844"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 166 · function

```
__init__(self, name, device_type, device_hash, address, parent=None)
```

AST · строки 166–167

```
167 Вызывает super().__init__(name, device_type, device_hash, address, parent=parent)
```

<a id="sym-2113845"></a>

## _add_control_buttons

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 169 · function

```
_add_control_buttons(self)
```

AST · строки 169–179

```
170 Вызывает super()._add_control_buttons()
171 Записывает в self.connect_button значение self.add_control_button(':/icons/images/icon_connect.png', icon_hover=':/icons/images/icon_connect_hover.png', icon_disabled=':/icons/images/icon_connect_disabled.png', icon_on=':/icons/images/icon_connected.png', icon_hover_on=':/icons/images/icon_connected_hover.png', icon_disabled_on=':/icons/images/icon_connected_disabled.png', tool_tip='Connect/Disconnect from listener')
179 Вызывает self.connect_button.clicked.connect(self.connect_button_clicked)
```

<a id="sym-2113846"></a>

## connect_button_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 181 · function

```
connect_button_clicked(self)
```

AST · строки 181–185

```
182 Если self.connect_button.isChecked()
183   Вызывает self._connect()
184 Иначе
185   Вызывает self._disconnect()
```

<a id="sym-2113847"></a>

## _connect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 187 · function

```
_connect(self)
```

AST · строки 187–192

```
189 Вызывает self.connect_button.setChecked(True)
192 Вызывает self.signal_device_widget_connect.emit(self)
```

<a id="sym-2113848"></a>

## _disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/sounddevices/plugin_sounddevices.py, строка 194 · function

```
_disconnect(self)
```

AST · строки 194–199

```
196 Вызывает self.connect_button.setChecked(False)
199 Вызывает self.signal_device_widget_disconnect.emit(self)
```

<a id="sym-2113849"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 18 · function

```
__init__(self)
```

AST · строки 18–27

```
19 Вызывает super().__init__()
21 Обновляет self._listener_path операцией : typing.Optional[pathlib.PurePath] = с None
22 Записывает в self.listener_mtime значение 0
23 Обновляет self.listener_ver операцией : typing.Optional[typing.Tuple[int, int, int]] = с None
24 Записывает в self.watcher значение QtCore.QFileSystemWatcher(self)
25 Вызывает self.watcher.directoryChanged.connect(self.on_dir_changed)
26 Вызывает self.watcher.fileChanged.connect(self.on_file_changed)
27 Обновляет self.thread операцией : typing.Optional[threading.Thread] = с None
```

<a id="sym-2113850"></a>

## listener_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 30 · function

```
str listener_dir(self)
```

AST · строки 30–31

```
31 Возвращает str(self._listener_path.parent) if self._listener_path else ''
```

<a id="sym-2113851"></a>

## listener_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 34 · function

```
str listener_path(self)
```

AST · строки 34–35

```
35 Возвращает str(self._listener_path) if self._listener_path else ''
```

<a id="sym-2113852"></a>

## update_listener_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 37 · function

```
update_listener_path(self, path: str)
```

AST · строки 37–47

```
38 Если path == str(self._listener_path)
39   Завершает вызов без значения
41 Если self._listener_path
42   Вызывает self.watcher.removePaths([self.listener_dir, self.listener_path])
44 Записывает в self._listener_path значение pathlib.PurePath(path)
45 Вызывает self._update_listener_info(self._listener_path)
47 Вызывает self.watcher.addPaths([self.listener_dir, self.listener_path])
```

<a id="sym-2113853"></a>

## on_dir_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 50 · function

```
on_dir_changed(self, changed_path)
```

AST · строки 50–56

```
51 Операция — assert self._listener_path
54 Если self.listener_path not in self.watcher.files()
55   Вызывает self.watcher.addPath(self.listener_path)
56   Вызывает self.on_file_changed(self.listener_path)
```

<a id="sym-2113854"></a>

## on_file_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 59 · function

```
on_file_changed(self, changed_path)
```

AST · строки 59–65

```
60 Операция — assert self._listener_path and self.listener_path == changed_path
63 Если not self.thread or not self.thread.is_alive()
64   Записывает в self.thread значение threading.Thread(target=self._update_listener_info, args=[self._listener_path])
65   Вызывает self.thread.start()
```

<a id="sym-2113855"></a>

## _update_listener_info

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/listener_watcher.py, строка 67 · function

```
_update_listener_info(self, purepath: pathlib.PurePath)
```

AST файла · строки 67–110

```
68 Записывает в updated значение False
69 Записывает в retries значение 5
70 Записывает в retry_interval_sec значение 1.0
71 Цикл с условием — while retries > 0
72   Обновляет retries операцией -= с 1
73   Защищённый блок — try
74     Записывает в path значение pathlib.Path(purepath).resolve(strict=True)
75     Записывает в mtime значение path.stat().st_mtime
78     Если mtime == self.listener_mtime
79       Завершает вызов без значения
81     Записывает в ver_out значение subprocess.check_output([str(path), '-version'], startupinfo=sb_utils.get_hidden_sp_startupinfo())
82     Записывает в match значение re.fullmatch(r'SwitchboardListener (\d+).(\d+).(\d+)', ver_out.decode())
83     Если match
84       Записывает в parsed_ver значение tuple(int(_) for _ in match.group(1,2,3))
85       Вызывает LOGGER.debug(f"Discovered listener v{version_helpers.version_str(parsed_ver)} at {path}")
86       Записывает в self.listener_mtime значение mtime
87       Записывает в self.listener_ver значение parsed_ver
88       Записывает в updated значение True
89       Выходит из ближайшего цикла или switch — break
90     Иначе
91       Вызывает LOGGER.error(f"Couldn't parse version output from invoking `{path} -version`: {ver_out.decode(errors='replace')}")
92       Вызывает time.sleep(retry_interval_sec)
93     Обработчик исключения — except FileNotFoundError as e
94       Выходит из ближайшего цикла или switch — break
95     Обработчик исключения — except PermissionError: # This happens if the file is in use by another process.
97       Вызывает time.sleep(retry_interval_sec)
98     Обработчик исключения — except subprocess.CalledProcessError as e
99       Вызывает LOGGER.error(f"Non-zero exit code ({e.returncode}) when invoking `{e.cmd}`", exc_info=e)
100       Вызывает time.sleep(retry_interval_sec)
101     Обработчик исключения — except OSError as e: # This can happen if the drive is locked (e.g. by Bitlocker)
103       Вызывает LOGGER.error(e)
104       Выходит из ближайшего цикла или switch — break
106 Если not updated
107   Записывает в self.listener_mtime значение 0
108   Записывает в self.listener_ver значение None
110 Вызывает self.signal_listener_changed.emit()
```

<a id="sym-2113856"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 18 · function

```
__init__(self, process: subprocess.Popen, device_name: str, device_ref: weakref.ReferenceType, log_file_path: str)
```

AST · строки 18–23

```
19 Записывает в self.process значение process
20 Записывает в self.device_name значение device_name
21 Записывает в self.device_ref значение device_ref
22 Записывает в self.log_file_path значение log_file_path
23 Записывает в self.launch_time значение time.time()
```

<a id="sym-2113857"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 34 · function

```
__init__(self)
```

AST · строки 34–40

```
35 Вызывает super().__init__()
36 Обновляет self._processes операцией : Dict[int, LogViewerProcessInfo] = с {}
37 Записывает в self._monitor_timer значение QtCore.QTimer()
38 Вызывает self._monitor_timer.timeout.connect(self._check_processes)
39 Вызывает self._monitor_timer.setInterval(2000)
40 Записывает в self._lock значение threading.Lock()
```

<a id="sym-2113858"></a>

## start_monitoring

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 42 · function

```
start_monitoring(self)
```

AST · строки 42–46

```
43 Операция — ''' Start the process monitoring timer '''
45 Если not self._monitor_timer.isActive()
46   Вызывает self._monitor_timer.start()
```

<a id="sym-2113859"></a>

## stop_monitoring

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 48 · function

```
stop_monitoring(self)
```

AST · строки 48–51

```
49 Операция — ''' Stop the process monitoring timer '''
50 Если self._monitor_timer.isActive()
51   Вызывает self._monitor_timer.stop()
```

<a id="sym-2113860"></a>

## register_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 53 · function

```
register_process(self, process: subprocess.Popen, device_name: str, device, log_file_path: str)
```

AST · строки 53–66

```
54 Операция — ''' Register a log viewer process for monitoring '''
55 В контексте — with self._lock
56   Защищённый блок — try
57     Записывает в device_ref значение weakref.ref(device)
58     Записывает в process_info значение LogViewerProcessInfo(process, device_name, device_ref, log_file_path)
59     Записывает в self._processes[process.pid] значение process_info
62     Если len(self._processes) == 1
63       Вызывает self.start_monitoring()
65     Обработчик исключения — except Exception as e
66       Вызывает LOGGER.error(f"LogViewerWatcher: Failed to register process: {e}")
```

<a id="sym-2113861"></a>

## unregister_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 68 · function

```
unregister_process(self, pid: int)
```

AST · строки 68–78

```
69 Операция — ''' Manually unregister a process (e.g., when stopping live log) '''
71 В контексте — with self._lock
72   Если pid in self._processes
74     Операция — del self._processes[pid]
77     Если not self._processes
78       Вызывает self.stop_monitoring()
```

<a id="sym-2113862"></a>

## terminate_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 80 · function

```
bool terminate_process(self, pid: int)
```

AST · строки 80–97

```
81 Операция — ''' Terminate a specific process by PID '''
83 В контексте — with self._lock
85   Если pid in self._processes
87     Записывает в process_info значение self._processes[pid]
89     Защищённый блок — try
90       Если process_info.process.poll() is None
91         Вызывает process_info.process.terminate()
92         Возвращает True
94       Обработчик исключения — except Exception as e
95         Вызывает LOGGER.error(f"LogViewerWatcher: Failed to terminate process PID {pid}: {e}")
97   Возвращает False
```

<a id="sym-2113863"></a>

## terminate_log_viewers_for_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 99 · function

```
terminate_log_viewers_for_device(self, device_name: str)
```

AST · строки 99–111

```
100 Операция — ''' Terminate all processes associated with a specific device '''
102 Записывает в pids_to_terminate значение []
104 В контексте — with self._lock
106   Цикл — for pid, process_info in self._processes.items()
107     Если process_info.device_name == device_name
108       Вызывает pids_to_terminate.append(pid)
110 Цикл — for pid in pids_to_terminate
111   Вызывает self.terminate_process(pid)
```

<a id="sym-2113864"></a>

## get_process_for_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 113 · function

```
Optional[subprocess.Popen] get_process_for_device(self, device_name: str)
```

AST · строки 113–120

```
114 Операция — ''' Get the process object for a device, if any '''
116 В контексте — with self._lock
117   Цикл — for process_info in self._processes.values()
118     Если process_info.device_name == device_name
119       Возвращает process_info.process
120 Возвращает None
```

<a id="sym-2113865"></a>

## _check_processes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/log_viewer_watcher.py, строка 123 · function

```
_check_processes(self)
```

AST · строки 123–170

```
124 Операция — ''' Check all registered processes and clean up terminated ones '''
126 Записывает в terminated_pids значение []
128 В контексте — with self._lock
129   Цикл — for pid, process_info in self._processes.items()
130     Защищённый блок — try: # Check if process has terminated
132       Если process_info.process.poll() is not None
133         Вызывает terminated_pids.append(pid)
135       Обработчик исключения — except Exception as e: # Process might be invalid, mark for removal
137         Вызывает LOGGER.warning(f"LogViewerWatcher: Error checking process PID {pid}: {e}")
138         Вызывает terminated_pids.append(pid)
142 Цикл — for pid in terminated_pids
143   В контексте — with self._lock
144     Если pid in self._processes
145       Записывает в process_info значение self._processes[pid]
146       Записывает в device_name значение process_info.device_name
147       Записывает в device_ref значение process_info.device_ref
150       Операция — del self._processes[pid]
153       Записывает в device значение device_ref() if device_ref else None
155       Если device
157         Вызывает QtCore.QMetaObject.invokeMethod( device, '_on_log_viewer_closed', QtCore.Qt.QueuedConnection )
161       Иначе
162         Вызывает LOGGER.info(f"LogViewerWatcher: Device '{device_name}' no longer exists")
165       Вызывает self.process_terminated.emit(device_name)
168 В контексте — with self._lock
169   Если not self._processes
170     Вызывает self.stop_monitoring()
```

<a id="sym-2113866"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 76 · function

```
__init__( self, name: str, puuid_dependency: Optional[uuid.UUID], puuid: uuid.UUID, msg_to_unreal_client: bytes, pid: int = 0, launch_fn: Callable[[], None] = lambda: None )
```

AST · строки 76–90

```
81 Записывает в self.name значение name
84 Записывает в self.puuid_dependency значение puuid_dependency
86 Записывает в self.puuid значение puuid
88 Записывает в self.msg_to_unreal_client значение msg_to_unreal_client
89 Записывает в self.launch_fn значение launch_fn
90 Записывает в self.pid значение pid
```

<a id="sym-2113867"></a>

## from_listener_process

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 93 · function

```
from_listener_process(cls, process)
```

AST · строки 93–101

```
94 Возвращает cls( puuid_dependency=None, puuid=uuid.UUID(process['uuid']), msg_to_unreal_client=b'', name=process['name'], pid=process['pid'], launch_fn=lambda: None, )
```

<a id="sym-2113868"></a>

## use_lock

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 104 · function

```
use_lock(func)
```

AST · строки 104–126

```
105 Операция — '''
    Decorator to ensure the decorated function is executed by a single thread
    at a time.
    '''
109 Операция — @wraps(func) def _use_lock(self, *args, **kwargs): self.lock.acquire() try: ret = func(self, *args, **kwargs) # Using the lock implies a write operation, which requires # updating the reader indexed caches. self._update_rd_caches() return ret finally: self.lock.release()
126 Возвращает _use_lock
```

<a id="sym-2113869"></a>

## use_lock::_use_lock

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 110 · function

```
use_lock::_use_lock(self, *args, **kwargs)
```

AST · строки 110–124

```
112 Вызывает self.lock.acquire()
114 Защищённый блок — try
115   Записывает в ret значение func(self, *args, **kwargs)
119   Вызывает self._update_rd_caches()
121   Возвращает ret
123 finally
124   Вызывает self.lock.release()
```

<a id="sym-2113870"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 141 · function

```
__init__(self)
```

AST · строки 141–154

```
144 Записывает в self.lock значение threading.Lock()
146 Обновляет self.queued_programs операцией : list[ProgramStartQueueItem] = с []
147 Обновляет self.starting_programs операцией : OrderedDict[uuid.UUID, ProgramStartQueueItem] = с OrderedDict()
150 Обновляет self.running_programs операцией : OrderedDict[uuid.UUID, ProgramStartQueueItem] = с OrderedDict()
153 Обновляет self.rd_running_progs_by_name операцией : dict[str, list[ProgramStartQueueItem]] = с dict()
154 Обновляет self.rd_puuid_by_name операцией : dict[str, uuid.UUID] = с dict()
```

<a id="sym-2113871"></a>

## reset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 159 · function

```
reset(self)
```

AST · строки 159–163

```
160 Операция — ''' Clears the list and any internal state '''
161 Записывает в self.queued_programs значение []
162 Записывает в self.starting_programs значение OrderedDict()
163 Записывает в self.running_programs значение OrderedDict()
```

<a id="sym-2113872"></a>

## on_program_started

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 166 · function

```
on_program_started(self, prog)
```

AST · строки 166–179

```
167 Операция — ''' Returns the name of the program that started
    Moves the program from starting_programs to running_programs
    '''
170 Защищённый блок — try
171   Вызывает self.starting_programs.pop(prog.puuid)
172   Обработчик исключения — except KeyError
173     Вызывает LOGGER.error( f"on_program_started::starting_programs.pop({prog.puuid}) " "KeyError")
177 Записывает в self.running_programs[prog.puuid] значение prog
179 Возвращает prog.name
```

<a id="sym-2113873"></a>

## on_program_ended

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 182 · function

```
on_program_ended(self, puuid, unreal_client)
```

AST · строки 182–219

```
183 Операция — ''' Returns the name of the program that ended
    Launches any dependent programs in the queue.
    Removes the program from starting_programs or running_programs.
    '''
188 Записывает в prog значение None
190 Если puuid is not None
192   Защищённый блок — try
193     Записывает в prog значение self.starting_programs.pop(puuid)
194     Обработчик исключения — except KeyError
195       Операция — pass
198   Если prog is None
199     Защищённый блок — try
200       Записывает в prog значение self.running_programs.pop(puuid)
201       Обработчик исключения — except KeyError
202         Операция — pass
205   Если prog is None
206     Записывает в programs значение [ program for program in self.queued_programs if program.puuid == puuid]
210     Цикл — for program in programs
211       Записывает в prog значение program
212       Вызывает self.queued_programs.remove(program)
214   Если prog is not None
215     Вызывает LOGGER.debug(f"Ended {prog.name} {prog.puuid}")
217 Вызывает self._launch_dependents(puuid=puuid, unreal_client=unreal_client)
219 Возвращает prog.name if prog else "unknown"
```

<a id="sym-2113874"></a>

## add

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 222 · function

```
None add(self, prog, unreal_client)
```

AST · строки 222–243

```
223 Операция — ''' Adds a new program to be started in the queue
    Must be of type ProgramStartQueueItem.
    It may start launch it right away if it doesn't have any dependencies. '''
227 Операция — assert isinstance(prog, ProgramStartQueueItem)
231 Если prog.puuid_dependency is not None
232   Защищённый блок — try
233     Вызывает self._name_from_puuid(prog.puuid_dependency)
234     Обработчик исключения — except KeyError
235       Вызывает LOGGER.debug( f"{prog.name} specified non-existent dependency on puuid " f"{prog.puuid_dependency}")
238       Записывает в prog.puuid_dependency значение None
240 Вызывает self.queued_programs.append(prog)
243 Вызывает self._launch_dependents(puuid=None, unreal_client=unreal_client)
```

<a id="sym-2113875"></a>

## clear_running_programs

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 246 · function

```
None clear_running_programs(self)
```

AST · строки 246–247

```
247 Вызывает self.running_programs.clear()
```

<a id="sym-2113876"></a>

## update_running_program

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 250 · function

```
None update_running_program(self, prog)
```

AST · строки 250–251

```
251 Записывает в self.running_programs[prog.puuid] значение prog
```

<a id="sym-2113877"></a>

## _launch_dependents

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 255 · function

```
_launch_dependents(self, puuid, unreal_client)
```

AST · строки 255–272

```
256 Операция — ''' Launches programs dependend on given puuid
    Do not call externally because it does not use the thread lock.
    '''
260 Записывает в progs_launched значение []
262 Цикл — for prog in self.queued_programs
263   Если prog.puuid_dependency is None or puuid == prog.puuid_dependency
265     Вызывает progs_launched.append(prog)
266     Записывает в self.starting_programs[prog.puuid] значение prog
268     Вызывает unreal_client.send_message(prog.msg_to_unreal_client)
269     Вызывает prog.launch_fn()
271 Цикл — for prog in progs_launched
272   Вызывает self.queued_programs.remove(prog)
```

<a id="sym-2113878"></a>

## _name_from_puuid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 274 · function

```
str _name_from_puuid(self, puuid)
```

AST · строки 274–286

```
275 Операция — ''' Returns the name of the specified program id '''
276 Цикл — for prog in self.queued_programs
277   Если prog.puuid == puuid
278     Возвращает prog.name
280 Цикл — for thedict in [self.starting_programs, self.running_programs]
281   Защищённый блок — try
282     Возвращает thedict[puuid].name
283     Обработчик исключения — except KeyError
284       Операция — pass
286 Выбрасывает исключение — raise KeyError
```

<a id="sym-2113879"></a>

## _update_rd_caches

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 288 · function

```
None _update_rd_caches(self)
```

AST · строки 288–325

```
289 Операция — ''' Updates the indexed dictionaries for the readers.
    This function assumes it is called by one of the writer functions
    that already hold the lock.
    '''
296 Обновляет rd_running_progs_by_name операцией : dict[str, list[ProgramStartQueueItem]] = с dict()
298 Цикл — for prog in self.running_programs.values()
300   Если prog.name not in rd_running_progs_by_name
301     Записывает в rd_running_progs_by_name[prog.name] значение []
303   Вызывает rd_running_progs_by_name[prog.name].append(prog)
307 Обновляет rd_puuid_by_name операцией : dict[str, uuid.UUID] = с dict()
313 Записывает в progs значение reversed( list(self.queued_programs) + list(self.starting_programs.values()) + list(self.running_programs.values()) )
319 Цикл — for prog in progs
320   Записывает в rd_puuid_by_name[prog.name] значение prog.puuid
324 Записывает в self.rd_running_progs_by_name значение rd_running_progs_by_name
325 Записывает в self.rd_puuid_by_name значение rd_puuid_by_name
```

<a id="sym-2113880"></a>

## running_programs_named

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 329 · function

```
list[ProgramStartQueueItem] running_programs_named(self, name)
```

AST · строки 329–331

```
330 Операция — ''' Returns the program ids of running programs named as specified '''
331 Возвращает self.rd_running_progs_by_name.get(name, [])
```

<a id="sym-2113881"></a>

## running_puuids_named

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 333 · function

```
list[uuid.UUID] running_puuids_named(self, name)
```

AST · строки 333–336

```
334 Операция — ''' Returns the program ids of running programs named as specified '''
335 Записывает в progs значение self.running_programs_named(name)
336 Возвращает [prog.puuid for prog in progs]
```

<a id="sym-2113882"></a>

## puuid_from_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 338 · function

```
uuid.UUID puuid_from_name(self, name: str)
```

AST · строки 338–345

```
339 Операция — '''
    Returns the puuid of the specified program name.

    Searches as to return the one most likely to return last - but not
    guaranteed to do so.
    '''
345 Возвращает self.rd_puuid_by_name[name]
```

<a id="sym-2113883"></a>

## running_programs_count

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 347 · function

```
int running_programs_count(self)
```

AST · строки 347–349

```
348 Операция — ''' Returns number of running programs '''
349 Возвращает sum(len(program_list) for program_list in self.rd_running_progs_by_name.values())
```

<a id="sym-2113884"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 362 · function

```
_create_widgets(self, override_device_name=None)
```

AST · строки 362–398

```
366 Записывает в combo значение sb_widgets.SearchableComboBox(None)
367 Вызывает combo.setSizePolicy(QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Preferred)
368 Вызывает combo.setFocusPolicy(QtCore.Qt.FocusPolicy.StrongFocus)
370 Вызывает self._update_combo_items(combo, override_device_name)
372 Вызывает combo.currentTextChanged.connect( lambda: self._validate_and_commit_value(combo, override_device_name) )
378 Записывает в btn_refresh значение sb_widgets.ControlQPushButton()
379 Вызывает btn_refresh.setIcon(QtGui.QIcon(':/icons/images/icon_refresh.png'))
380 Вызывает btn_refresh.setProperty("frameless", True)
381 Вызывает btn_refresh.setToolTip("Refresh list")
382 Вызывает btn_refresh.setDefault(False)
383 Вызывает btn_refresh.setAutoDefault(False)
384 Вызывает btn_refresh.clicked.connect( lambda: self._refresh_list(combo, override_device_name) )
390 Записывает в layout значение QtWidgets.QHBoxLayout()
392 Вызывает layout.addWidget(combo)
393 Вызывает layout.addWidget(btn_refresh)
396 Вызывает self.set_widget(widget=combo, override_device_name=override_device_name)
398 Возвращает layout
```

<a id="sym-2113885"></a>

## _refresh_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 400 · function

```
_refresh_list(self, combo:QtWidgets.QComboBox, override_device_name:Optional[str] = None)
```

AST · строки 400–404

```
401 Операция — ''' Traveses the content to refresh the list of live link presets available '''
403 Вызывает DeviceUnreal.analyze_project_assets()
404 Вызывает self._update_combo_items(combo, override_device_name)
```

<a id="sym-2113886"></a>

## _validate_and_commit_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 406 · function

```
_validate_and_commit_value(self, combo: QtWidgets.QComboBox, override_device_name:Optional[str] = None)
```

AST · строки 406–415

```
408 Обновляет asset операцией : Asset = с combo.currentData()
410 Записывает в value_str значение ''
412 Если asset
413   Записывает в value_str значение asset.gamepath
415 Вызывает self._on_widget_value_changed(value_str, override_device_name=override_device_name)
```

<a id="sym-2113887"></a>

## _update_combo_items

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 417 · function

```
_update_combo_items(self, combo: QtWidgets.QComboBox, override_device_name)
```

AST · строки 417–454

```
418 Операция — '''
    Populate the combobox itself with known list of live link presets available.
    Makes sure that the currently selected preset is preserved, unless it is not found,
    in which case it defaults to no preset.
    '''
425 Записывает в cur_value значение self.get_value(override_device_name)
428 Вызывает combo.clear()
431 Записывает в noneasset значение Asset(id=0, project=None, assettype=None, gamepath='', name='', localpath='')
432 Вызывает combo.addItem(noneasset.name, noneasset)
434 Записывает в project значение SBCache().query_project(CONFIG.UPROJECT_PATH.get_value())
435 Если project is None
436   Завершает вызов без значения
438 Записывает в assets значение SBCache().query_assets_by_classname( project=project, classnames=self._classnames())
442 Записывает в assets значение sorted(assets, key=lambda x: x.name)
445 Цикл — for idx, asset in zip(count(1), assets)
446   Вызывает combo.addItem(asset.name.removesuffix('.uasset'), asset)
447   Вызывает combo.setItemData(idx, asset.gamepath.removesuffix('.uasset'), QtCore.Qt.ItemDataRole.ToolTipRole)
451 Цикл — for item_idx in range(combo.count())
452   Если cur_value == combo.itemData(item_idx).gamepath
453     Вызывает combo.setCurrentIndex(item_idx)
454     Выходит из ближайшего цикла или switch — break
```

<a id="sym-2113888"></a>

## _classnames

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 457 · function

```
Iterable[str] _classnames(self)
```

AST · строки 457–459

```
458 Операция — ''' Return the valid class names of this type of asset '''
459 Операция — assert False, "Must be implemented by derived classes"
```

<a id="sym-2113889"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 461 · function

```
_on_setting_changed( self, new_value: str, override_device_name: Optional[str] = None)
```

AST · строки 461–484

```
465 Записывает в combo значение self.get_widget(override_device_name=override_device_name)
467 Если not combo
468   Завершает вызов без значения
470 Защищённый блок — try
471   Обновляет asset операцией : Asset = с combo.currentData()
472   Записывает в old_value значение asset.gamepath
473   Обработчик исключения — except (AttributeError, TypeError)
474     Записывает в old_value значение ''
476 Записывает в new_str_value значение new_value
479 Если new_str_value != old_value
480   Цикл — for item_idx in range(combo.count())
481     Обновляет asset операцией : Asset = с combo.itemData(item_idx)
482     Если new_str_value == asset.gamepath
483       Вызывает combo.setCurrentIndex(item_idx)
484       Выходит из ближайшего цикла или switch — break
```

<a id="sym-2113890"></a>

## _classnames

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 490 · function

```
Iterable[str] _classnames(self)
```

AST · строки 490–492

```
491 Операция — ''' Return the valid class names of this type of asset '''
492 Возвращает DeviceUnreal.LIVELINKPRESET_CLASS_NAMES
```

<a id="sym-2113891"></a>

## _classnames

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 498 · function

```
Iterable[str] _classnames(self)
```

AST · строки 498–500

```
499 Операция — ''' Return the valid class names of this type of asset '''
500 Возвращает DeviceUnreal.MEDIAPROFILE_CLASS_NAMES
```

<a id="sym-2113892"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 505 · function

```
__init__(self, catid: Union[str, uuid.UUID], name: str)
```

AST · строки 505–510

```
506 Если isinstance(catid, str)
507   Записывает в catid значение uuid.UUID(catid)
509 Записывает в self.catid значение catid
510 Записывает в self.name значение name
```

<a id="sym-2113893"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 512 · function

```
str __str__(self)
```

AST · строки 512–514

```
513 Операция — ''' Determines the text displayed in the `MultiSelectionComboBox`. '''
514 Возвращает self.name
```

<a id="sym-2113894"></a>

## __eq__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 516 · function

```
__eq__(self, other: object)
```

AST · строки 516–521

```
517 Операция — ''' Two category options compare equal if their UUIDs are equal. '''
518 Если isinstance(other, SyncCategoryOption)
519   Возвращает self.catid == other.catid
520 Иначе
521   Возвращает False
```

<a id="sym-2113895"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 898 · function

```
__init__(self, engine_dir: Optional[str], proj_dir: Optional[str])
```

AST · строки 898–902

```
899 Вызывает super().__init__()
900 Записывает в self.engine_dir значение engine_dir
901 Записывает в self.proj_dir значение proj_dir
902 Записывает в self.signals значение self.Signals()
```

<a id="sym-2113896"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 904 · function

```
run(self)
```

AST · строки 904–907

```
905 Записывает в ugs_config значение ugs_utils.parse_depot_ugs_configs( self.engine_dir, self.proj_dir)
907 Вызывает self.signals.result.emit(ugs_config)
```

<a id="sym-2113897"></a>

## p4_refresh_ugs_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 913 · function

```
p4_refresh_ugs_config(cls)
```

AST · строки 913–940

```
914 Если DeviceUnreal.ugs_config is None
916   Вложенное определение — def refresh():
919   Вызывает CONFIG.P4_ENABLED.signal_setting_changed.connect(refresh)
920   Вызывает CONFIG.P4_ENGINE_PATH.signal_setting_changed.connect(refresh)
921   Вызывает CONFIG.P4_PROJECT_PATH.signal_setting_changed.connect(refresh)
923 Если not CONFIG.P4_ENABLED.get_value()
924   Записывает в DeviceUnreal.ugs_config значение ugs_utils.IniParser()
925   Завершает вызов без значения
927 Если DeviceUnreal._pending_ugs_config_refresh
928   Завершает вызов без значения
929 Иначе, если DeviceUnreal._ugs_config_runnable
930   Записывает в DeviceUnreal._pending_ugs_config_refresh значение True
931   Завершает вызов без значения
933 Записывает в engine_dir значение CONFIG.P4_ENGINE_PATH.get_value() or None
934 Записывает в project_dir значение CONFIG.P4_PROJECT_PATH.get_value() or None
935 Записывает в DeviceUnreal._ugs_config_runnable значение DeviceUnreal.UgsConfigRunnable( engine_dir, project_dir)
938 Вызывает DeviceUnreal._ugs_config_runnable.signals.result.connect( DeviceUnreal._on_updated_ugs_config)
940 Вызывает QtCore.QThreadPool.globalInstance().start(DeviceUnreal._ugs_config_runnable)
```

<a id="sym-2113898"></a>

## p4_refresh_ugs_config::refresh

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 916 · function

```
p4_refresh_ugs_config::refresh()
```

AST · строки 916–917

```
917 Вызывает DeviceUnreal.p4_refresh_ugs_config()
```

<a id="sym-2113899"></a>

## _on_updated_ugs_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 943 · function

```
_on_updated_ugs_config(cls, ugs_config: ugs_utils.IniParser)
```

AST · строки 943–968

```
944 Записывает в cls.ugs_config значение ugs_config
946 Операция — assert cls._ugs_config_runnable is not None
947 Вызывает cls._ugs_config_runnable.signals.result.disconnect( cls._on_updated_ugs_config)
949 Записывает в cls._ugs_config_runnable значение None
951 Если cls._pending_ugs_config_refresh
952   Записывает в cls._pending_ugs_config_refresh значение False
953   Вызывает cls.p4_refresh_ugs_config()
954   Завершает вызов без значения
956 Записывает в sync_filters значение ugs_utils.SyncFilters()
957 Вызывает sync_filters.read_categories_from_ini_parser(cls.ugs_config)
958 Записывает в sync_filters.categories значение dict(sorted( sync_filters.categories.items(), key=lambda item: item[1].name))
962 Записывает в include_setting значение DeviceUnreal.csettings['included_sync_categories']
963 Вызывает include_setting.possible_values.clear()
964 Цикл — for category in sync_filters.categories.values()
965   Записывает в option значение SyncCategoryOption(category.catid, category.name)
966   Вызывает include_setting.possible_values.append(option)
968 Вызывает cls.static_signals.ugs_config_updated_signal.emit(ugs_config)
```

<a id="sym-2113900"></a>

## get_designated_local_builder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 971 · function

```
Optional[DeviceUnreal] get_designated_local_builder(cls)
```

AST · строки 971–1008

```
972 Операция — '''
    Selects and returns a local `DeviceUnreal` (or derived class) device.

    This is the device tasked with building the multiuser server and
    listener executables.
    '''
979 Вложенное определение — def ips_for_host(host: str) -> list[IPv4Address]:
989 Записывает в address_to_device_map значение dict[IPv4Address, DeviceUnreal]()
990 Цикл — for device in cls.active_unreal_devices
991   Цикл — for ip in ips_for_host(device.address)
992     Записывает в address_to_device_map[ip] значение device
994 Записывает в local_addr_set значение set(ips_for_host(SETTINGS.ADDRESS.get_value()))
995 Записывает в device_addr_set значение set(address_to_device_map.keys())
997 Записывает в local_device_addrs значение local_addr_set.intersection(device_addr_set)
998 Цикл — for local_device_addr in local_device_addrs
999   Записывает в local_device значение address_to_device_map[local_device_addr]
1000   Если local_device.is_disconnected
1001     Переходит к следующей итерации — continue
1002   Иначе
1003     Возвращает local_device
1005 Защищённый блок — try
1006   Возвращает address_to_device_map[list(local_device_addrs)[0]]
1007   Обработчик исключения — except (IndexError, KeyError)
1008     Возвращает None
```

<a id="sym-2113901"></a>

## get_designated_local_builder::ips_for_host

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 979 · function

```
list[IPv4Address] get_designated_local_builder::ips_for_host(host: str)
```

AST · строки 979–986

```
980 Защищённый блок — try
981   Записывает в (primary_name, aliases, ipstrs) значение socket.gethostbyname_ex(host)
982   Возвращает [IPv4Address(ipstr) for ipstr in ipstrs]
983   Обработчик исключения — except Exception as exc
984     Вызывает LOGGER.error('get_designated_local_builder(): ' f"gethostbyname_ex('{host}') exception", exc)
986     Возвращает []
```

<a id="sym-2113902"></a>

## is_designated_local_builder

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1010 · function

```
bool is_designated_local_builder(self)
```

AST · строки 1010–1011

```
1011 Возвращает self is DeviceUnreal.get_designated_local_builder()
```

<a id="sym-2113903"></a>

## is_connected_and_authenticated

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1013 · function

```
bool is_connected_and_authenticated(self)
```

AST · строки 1013–1018

```
1014 Операция — ''' Returns true if it is connected to the listener and authenticated.
    If true, it means that the application layer can have normal communiations with
    the device
    '''
1018 Возвращает self.unreal_client.is_connected and self.unreal_client.is_authenticated
```

<a id="sym-2113904"></a>

## _queue_notify_redeploy

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1021 · function

```
_queue_notify_redeploy(self)
```

AST · строки 1021–1032

```
1023 Если threading.current_thread() is not threading.main_thread()
1024   Вызывает QtCore.QMetaObject.invokeMethod( self, '_queue_notify_redeploy', QtCore.Qt.QueuedConnection)
1026   Завершает вызов без значения
1030 Если not DeviceUnreal._pending_notify_redeploy
1031   Вызывает QtCore.QTimer.singleShot(100, self._notify_redeploy)
1032   Записывает в DeviceUnreal._pending_notify_redeploy значение True
```

<a id="sym-2113905"></a>

## _notify_redeploy

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1034 · function

```
_notify_redeploy(self)
```

AST · строки 1034–1038

```
1035 Записывает в dlg значение RedeployListenerDialog( DeviceUnreal.active_unreal_devices, DeviceUnreal.listener_watcher)
1037 Вызывает dlg.exec()
1038 Записывает в DeviceUnreal._pending_notify_redeploy значение False
```

<a id="sym-2113906"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1040 · function

```
__init__(self, name, address, **kwargs)
```

AST · строки 1040–1276

```
1041 Вызывает super().__init__(name, address, **kwargs)
1043 Записывает в self.unreal_client значение ListenerClient( address=self.address, port=DeviceUnreal.csettings['port'].get_value(self.name), buffer_size=DeviceUnreal.csettings['buffer_size'].get_value(self.name), parent=self, )
1050 Записывает в roles значение kwargs.get("roles", [])
1052 Записывает в weak_self значение weakref.ref(self)
1054 Записывает в self.setting_roles значение MultiOptionSetting( attr_name="roles", nice_name="Roles", value=roles, tool_tip="List of roles for this device", category="UE Settings", refresh_callback=lambda _: weak_self() and weak_self()._refresh_roles(), )
1063 Записывает в self.setting_ddc_build_platforms значение MultiOptionSetting( attr_name="ddc_build_platforms", nice_name="DDC Build Platforms", value=["Windows", "WindowsEditor", "Linux", "LinuxEditor"], tool_tip="List of platforms for which to build the DDC cache for this device", category="General Settings", )
1071 Записывает в autojoin_mu_server значение kwargs.get("autojoin_mu_server", True)
1072 Записывает в self.autojoin_mu_server значение BoolSetting( attr_name="autojoin_mu_server", nice_name="Auto join Multi-user Server", value=autojoin_mu_server, show_ui=False, )
1079 Записывает в self.last_launch_command значение StringSetting( attr_name="last_launch_command", nice_name="Last Launch Command", value=kwargs.get("last_launch_command", ''), show_ui=False, )
1086 Записывает в self.last_log_path значение FilePathSetting( attr_name="last_log_path", nice_name="Last Log Path", value=kwargs.get("last_log_path", ''), show_ui=False, )
1093 Записывает в self.last_trace_path значение FilePathSetting( attr_name="last_trace_path", nice_name="Last Insights Trace Path", value=kwargs.get("last_trace_path", ''), show_ui=False, )
1100 Записывает в self.last_sync_filter_hash значение StringSetting( attr_name="last_sync_filter_hash", nice_name="Last UGS Sync Filter Hash", value=kwargs.get('last_sync_filter_hash', ''), show_ui=False, )
1107 Записывает в self.exclude_from_build значение BoolSetting( attr_name="exclude_from_build", nice_name="Exclude from build", value=kwargs.get("exclude_from_build", False), tool_tip="Whether to exclude this device from builds", category="General Settings", )
1115 Записывает в self.exclude_from_insights значение BoolSetting( attr_name="exclude_from_insights", nice_name="Exclude from Insights trace", value=kwargs.get("exclude_from_insights", False), tool_tip="Whether to exclude device from Unreal Insights traces", category="General Settings", )
1123 Вызывает self.setting_address.signal_setting_changed.connect( self.on_setting_address_changed)
1125 Вызывает DeviceUnreal.csettings['port'].signal_setting_changed.connect( self.on_setting_port_changed)
1127 Вызывает CONFIG.ENGINE_SYNC_METHOD.signal_setting_changed.connect( self.on_engine_sync_method_changed)
1130 Записывает в osc_port_setting значение DeviceUnreal.csettings['osc_port']
1132 Вызывает osc_port_setting.signal_setting_changed.connect( lambda: weak_self() and weak_self()._check_recreate_osc_client() )
1135 Вызывает osc_port_setting.signal_setting_overridden.connect( lambda: weak_self() and weak_self()._check_recreate_osc_client() )
1141 Вызывает self._load_local_roles()
1142 Вызывает CONFIG.UPROJECT_PATH.signal_setting_changed.connect( lambda *_: weak_self() and weak_self()._refresh_roles())
1144 Записывает в roles_filename_setting значение DeviceUnreal.csettings['roles_filename']
1145 Вызывает roles_filename_setting.signal_setting_changed.connect( lambda *_: weak_self() and weak_self()._refresh_roles())
1147 Вызывает roles_filename_setting.signal_setting_overridden.connect( lambda device_name, *_: weak_self() and device_name == weak_self().name and weak_self()._refresh_roles())
1151 Записывает в self.auto_connect значение False
1153 Записывает в self.runtime_str значение ""
1162 Записывает в self.inflight_project_cl значение None
1163 Записывает в self.inflight_engine_cl значение None
1164 Обновляет self.inflight_sync_hash операцией : Optional[str] = с None
1168 Обновляет self._synced_changelist операцией : Optional[int] = с None
1169 Обновляет self._synced_compatible_cl операцией : Optional[int] = с None
1173 Обновляет self._built_eng_changelist операцией : Optional[int] = с None
1174 Обновляет self._built_eng_compatible_cl операцией : Optional[int] = с None
1178 Обновляет self._built_proj_changelist операцией : Optional[int] = с None
1179 Обновляет self._built_proj_compatible_cl операцией : Optional[int] = с None
1181 Записывает в listener_qt_handler значение self.unreal_client.listener_qt_handler
1182 Вызывает listener_qt_handler.listener_connecting.connect( super().connecting_listener, QtCore.Qt.QueuedConnection)
1184 Вызывает listener_qt_handler.listener_connected.connect( super().connect_listener, QtCore.Qt.QueuedConnection)
1186 Вызывает listener_qt_handler.listener_connected.connect( self._on_listener_connected, QtCore.Qt.QueuedConnection)
1188 Вызывает listener_qt_handler.listener_connection_failed.connect( self._on_listener_connection_failed, QtCore.Qt.QueuedConnection)
1192 Записывает в self.unreal_client.disconnect_delegate значение (self.on_listener_disconnect)
1193 Записывает в self.unreal_client.receive_file_completed_delegate значение (self.on_file_received)
1194 Записывает в self.unreal_client.receive_file_failed_delegate значение (self.on_file_receive_failed)
1195 Записывает в self.unreal_client.delegates["state"] значение (self.on_listener_state)
1196 Записывает в self.unreal_client.delegates["kill"] значение (self.on_program_killed)
1197 Записывает в self.unreal_client.delegates["programstdout"] значение (self.on_listener_programstdout)
1198 Записывает в self.unreal_client.delegates["program ended"] значение (self.on_program_ended)
1199 Записывает в self.unreal_client.delegates["program started"] значение (self.on_program_started)
1200 Записывает в self.unreal_client.delegates["program killed"] значение (self.on_program_killed)
1202 Записывает в self.unreal_client.delegates["start"] значение (self.on_program_started)
1203 Записывает в self.unreal_client.delegates["live log data"] значение (self.on_live_log_data)
1206 Записывает в self.live_log_streaming значение False
1207 Записывает в self.live_log_file_path значение None
1208 Записывает в self.live_log_local_file значение None
1211 Записывает в self.process_log_files значение {}
1213 Записывает в self.osc_connection_timer значение QtCore.QTimer(self)
1214 Вызывает self.osc_connection_timer.timeout.connect(self._try_connect_osc)
1220 Вызывает self.unreal_started_signal.connect(self.on_unreal_started)
1223 Записывает в self.program_start_queue значение ProgramStartQueue()
1226 Обновляет self.platform_binary_directory операцией : str = с ''
1229 Если not DeviceUnreal.rsync_server.is_running()
1231   Вложенное определение — def update_incoming_logs_path():
1240   Вызывает update_incoming_logs_path()
1242   Записывает в log_download_dir значение DeviceUnreal.csettings['log_download_dir']
1243   Вызывает log_download_dir.signal_setting_changed.connect( update_incoming_logs_path)
1247   Вложенное определение — def update_log_path_on_project_path_changed():
1251   Вызывает CONFIG.UPROJECT_PATH.signal_setting_changed.connect( update_log_path_on_project_path_changed)
1255   Вложенное определение — def launch_rsync_server():
1262   Вызывает launch_rsync_server()
1263   Вызывает DeviceUnreal.csettings[ 'rsync_port'].signal_setting_changed.connect( launch_rsync_server)
1267 Если self.ugs_config is None and self._ugs_config_runnable is None
1268   Вызывает self.p4_refresh_ugs_config()
1270 Записывает в app значение QtCore.QCoreApplication.instance()
1271 Вызывает app.aboutToQuit.connect(self._on_about_to_quit)
1273 Обновляет self._widget_classes операцией : set[str] = с set()
1276 Вызывает self.check_settings_valid()
```

<a id="sym-2113907"></a>

## __init__::update_incoming_logs_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1231 · function

```
__init__::update_incoming_logs_path()
```

AST · строки 1231–1238

```
1232 Записывает в log_dir значение DeviceUnreal.get_log_download_dir()
1233 Защищённый блок — try
1234   Вызывает DeviceUnreal.rsync_server.set_incoming_logs_path(log_dir)
1235   Обработчик исключения — except RuntimeError as exc
1236     Вызывает LOGGER.error( f'update_incoming_logs_path failed for path {log_dir}', exc_info=exc)
```

<a id="sym-2113908"></a>

## __init__::update_log_path_on_project_path_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1247 · function

```
__init__::update_log_path_on_project_path_changed()
```

AST · строки 1247–1249

```
1248 Если not log_download_dir.get_value().strip()
1249   Вызывает update_incoming_logs_path()
```

<a id="sym-2113909"></a>

## __init__::launch_rsync_server

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1255 · function

```
__init__::launch_rsync_server()
```

AST · строки 1255–1260

```
1256 Если DeviceUnreal.rsync_server.is_running()
1257   Вызывает DeviceUnreal.rsync_server.shutdown()
1259 Записывает в rsync_port значение DeviceUnreal.csettings['rsync_port'].get_value()
1260 Вызывает DeviceUnreal.rsync_server.launch(port=rsync_port)
```

<a id="sym-2113910"></a>

## init

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1278 · function

```
init(self, widget_class, icons)
```

AST · строки 1278–1291

```
1279 Вызывает super().init(widget_class, icons)
1281 Записывает в weak_self значение weakref.ref(self)
1283 Вызывает self.exclude_from_build.signal_setting_changed.connect( lambda _, new_value: weak_self() and weak_self().on_setting_exclude_from_build_changed(new_value) )
1286 Вызывает self.on_setting_exclude_from_build_changed(self.exclude_from_build.get_value())
1288 Вызывает self.exclude_from_insights.signal_setting_changed.connect( lambda _, new_value: weak_self() and weak_self().on_setting_exclude_from_insights_changed(new_value) )
1291 Вызывает self.on_setting_exclude_from_insights_changed(self.exclude_from_insights.get_value())
```

<a id="sym-2113911"></a>

## should_allow_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1293 · function

```
bool should_allow_exit(self, close_req_id: int)
```

AST · строки 1293–1295

```
1295 Возвращает DeviceUnreal._should_allow_exit(close_req_id)
```

<a id="sym-2113912"></a>

## _should_allow_exit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1300 · function

```
bool _should_allow_exit(cls, close_req_id: int)
```

AST · строки 1300–1325

```
1303 Если close_req_id == cls._last_close_req_id
1304   Возвращает True
1305 Иначе
1306   Записывает в cls._last_close_req_id значение close_req_id
1308 Записывает в log_xfer_devices значение [ dev for dev in DeviceUnreal.active_unreal_devices if dev.transfer_in_progress]
1312 Если len(log_xfer_devices) == 0
1313   Возвращает True
1315 Записывает в log_xfer_names значение [device.name for device in log_xfer_devices]
1317 Записывает в msg_result значение QtWidgets.QMessageBox.warning( None, 'Log Transfers In Progress', 'The following devices are still transferring their log files to ' f'Switchboard: {", ".join(log_xfer_names)}\n\n' 'If you exit Switchboard, these transfers will be interrupted. ' 'Do you still want to exit Switchboard?', QtWidgets.QMessageBox.Yes | QtWidgets.QMessageBox.No)
1325 Возвращает msg_result == QtWidgets.QMessageBox.Yes
```

<a id="sym-2113913"></a>

## added_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1328 · function

```
added_device(cls, device: DeviceUnreal)
```

AST · строки 1328–1344

```
1329 Операция — '''
    Implementation of base class function. Called when one of our plugin
    devices has been added.
    '''
1333 Операция — assert device not in DeviceUnreal.active_unreal_devices
1334 Вызывает DeviceUnreal.active_unreal_devices.add(device)
1336 Вызывает DeviceUnreal.listener_watcher.update_listener_path( CONFIG.listener_path())
1339 Вызывает DeviceUnreal.rsync_server.register_client( device, device.name, device.address)
1341 Вызывает device.widget.signal_device_name_changed.connect( device.reregister_rsync_client)
1343 Вызывает device.setting_address.signal_setting_changed.connect( device.reregister_rsync_client)
```

<a id="sym-2113914"></a>

## removed_device

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1347 · function

```
removed_device(cls, device: DeviceUnreal)
```

AST · строки 1347–1363

```
1348 Операция — '''
    Implementation of base class function. Called when one of our plugin
    devices has been removed.
    '''
1352 Операция — assert device in DeviceUnreal.active_unreal_devices
1353 Вызывает DeviceUnreal.active_unreal_devices.remove(device)
1355 Вызывает DeviceUnreal.rsync_server.unregister_client(device)
1356 Вызывает device.widget.signal_device_name_changed.disconnect( device.reregister_rsync_client)
1358 Вызывает device.setting_address.signal_setting_changed.disconnect( device.reregister_rsync_client)
1361 Если len(DeviceUnreal.active_unreal_devices) == 0
1362   Если DeviceUnreal.rsync_server.is_running()
1363     Вызывает DeviceUnreal.rsync_server.shutdown()
```

<a id="sym-2113915"></a>

## _on_listener_connected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1366 · function

```
_on_listener_connected(self)
```

AST · строки 1366–1367

```
1367 Операция — pass
```

<a id="sym-2113916"></a>

## _on_about_to_quit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1370 · function

```
_on_about_to_quit(self)
```

AST · строки 1370–1372

```
1371 Если DeviceUnreal.rsync_server.is_running()
1372   Вызывает DeviceUnreal.rsync_server.shutdown()
```

<a id="sym-2113917"></a>

## plugin_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1375 · function

```
plugin_settings(cls)
```

AST · строки 1375–1376

```
1376 Возвращает Device.plugin_settings() + list(DeviceUnreal.csettings.values())
```

<a id="sym-2113918"></a>

## setting_overrides

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1378 · function

```
setting_overrides(self)
```

AST · строки 1378–1401

```
1379 Записывает в overrides значение super().setting_overrides() + [ Device.csettings['is_recording_device'], DeviceUnreal.csettings['osc_port'], DeviceUnreal.csettings['command_line_arguments'], DeviceUnreal.csettings['exec_cmds'], DeviceUnreal.csettings['dp_cvars'], DeviceUnreal.csettings['max_gpu_count'], DeviceUnreal.csettings['priority_modifier'], DeviceUnreal.csettings['auto_decline_package_recovery'], DeviceUnreal.csettings['udpmessaging_unicast_endpoint'], DeviceUnreal.csettings['udpmessaging_extra_static_endpoints'], DeviceUnreal.csettings['livelink_preset'], DeviceUnreal.csettings['mediaprofile'], CONFIG.ENGINE_DIR, CONFIG.SOURCE_CONTROL_WORKSPACE, CONFIG.PROJECT_WORKSPACE, CONFIG.UPROJECT_PATH, ]
1398 Если ENABLE_UGS_SUPPORT
1399   Вызывает overrides.append(DeviceUnreal.csettings['unrealgamesync_lib_dir'])
1401 Возвращает overrides
```

<a id="sym-2113919"></a>

## sort_setting_categories_from_preferred_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1404 · function

```
OrderedDict sort_setting_categories_from_preferred_list(cls, categories: Dict, preferred_order: list[str])
```

AST · строки 1404–1420

```
1405 Операция — ''' Sorts using the order in the given list of preferred categories '''
1409 Записывает в preferred_dict значение {key: idx for (idx, key) in enumerate(preferred_order)}
1412 Вложенное определение — def custom_sort_key(item):
1420 Возвращает OrderedDict(sorted(categories.items(), key=custom_sort_key))
```

<a id="sym-2113920"></a>

## sort_setting_categories_from_preferred_list::custom_sort_key

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1412 · function

```
sort_setting_categories_from_preferred_list::custom_sort_key(item)
```

AST · строки 1412–1416

```
1413 Записывает в key значение item[0]
1416 Возвращает (preferred_dict.get(key, len(preferred_order)), key)
```

<a id="sym-2113921"></a>

## sort_setting_categories

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1423 · function

```
OrderedDict sort_setting_categories(cls, categories: Dict)
```

AST · строки 1423–1443

```
1424 Операция — ''' Overrides base implementation '''
1426 Записывает в preferred_order значение [ 'General Settings', 'Source Control Settings', 'Command Line Args', 'Tools Settings', 'GPU/CPU Settings', 'UE Settings', 'Render Settings', 'Network Settings', 'Multi-User Settings', 'Multiplayer Settings', 'Device Settings', 'Misc', ]
1441 Возвращает DeviceUnreal.sort_setting_categories_from_preferred_list( categories=categories, preferred_order=preferred_order)
```

<a id="sym-2113922"></a>

## device_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1445 · function

```
device_settings(self)
```

AST · строки 1445–1456

```
1446 Возвращает super().device_settings() + [ self.setting_roles, self.setting_ddc_build_platforms, self.autojoin_mu_server, self.last_launch_command, self.last_log_path, self.last_trace_path, self.exclude_from_build, self.exclude_from_insights, self.last_sync_filter_hash, ]
```

<a id="sym-2113923"></a>

## check_settings_valid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1458 · function

```
bool check_settings_valid(self)
```

AST · строки 1458–1487

```
1459 Записывает в valid значение True
1462 Обновляет device_extra_args_lower операцией : str = с self.extra_cmdline_args_setting.lower()
1463 Если '-udpmessaging_transport_unicast' in device_extra_args_lower
1464   Вызывает LOGGER.error( f'{self.name}: Command line arguments include ' '-UDPMESSAGING_TRANSPORT_UNICAST; use the "Unicast Endpoint" ' 'setting instead.')
1468   Записывает в valid значение False
1470 Если '-udpmessaging_transport_static' in device_extra_args_lower
1471   Вызывает LOGGER.error( f'{self.name}: Command line arguments include ' '-UDPMESSAGING_TRANSPORT_STATIC; use the ' '"Extra Static Endpoints" setting instead.')
1475   Записывает в valid значение False
1478 Обновляет muserver_extra_args_lower операцией : str = с ( CONFIG.MUSERVER_COMMAND_LINE_ARGUMENTS.get_value().lower())
1480 Если '-udpmessaging_transport_unicast' in muserver_extra_args_lower
1481   Вызывает LOGGER.error( f'{self.name}: Multi-user server command line arguments ' 'include -UDPMESSAGING_TRANSPORT_UNICAST; use the ' '"Unicast Endpoint" setting instead.')
1485   Записывает в valid значение False
1487 Возвращает valid
```

<a id="sym-2113924"></a>

## conform_asset_gamepath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1489 · function

```
str conform_asset_gamepath(self, gamepath: str, ext: str = '.uasset')
```

AST · строки 1489–1500

```
1490 Операция — ''' Conforms the given gamepath, which can include file extension, to the //Game/../MyAsset.MyAsset convention
    e.g.
        /Game/Folder/MyAssetName.uasset -> /Game/Folder/MyAssetName.MyAssetName
    '''
1495 Если gamepath.endswith(ext)
1496   Записывает в gamepath значение gamepath[:len(gamepath)-len(ext)]
1498 Записывает в name значение os.path.basename(os.path.normpath(gamepath))
1500 Возвращает f"{gamepath}.{name}"
```

<a id="sym-2113925"></a>

## exec_command_for_livelink_preset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1502 · function

```
str exec_command_for_livelink_preset(self, livelink_preset_gamepath: str)
```

AST · строки 1502–1512

```
1503 Операция — ''' Returns the exec command string to enable the given livelink preset gamepath
    LiveLink presets can be applied as ExecCmds
    e.g. of command:
        "LiveLink.Preset.Apply Preset=/Game/Folder/MyLiveLinkPreset.MyLiveLinkPreset"
    '''
1509 Если not livelink_preset_gamepath
1510   Выбрасывает исключение — raise ValueError
1512 Возвращает f"LiveLink.Preset.Apply Preset={self.conform_asset_gamepath(livelink_preset_gamepath)}"
```

<a id="sym-2113926"></a>

## dpcvar_for_mediaprofile

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1514 · function

```
str dpcvar_for_mediaprofile(self, mediaprofile_gamepath: str)
```

AST · строки 1514–1524

```
1515 Операция — ''' Returns the dpcvar assignment string to enable the given mediaprofile gamepath
    Media profiles can be applied as early cvars
    e.g.:
      "MediaUtils.StartupProfile=/Game/Media/MyMediaProfile.MyMediaProfile"
    '''
1521 Если not mediaprofile_gamepath
1522   Выбрасывает исключение — raise ValueError
1524 Возвращает f"MediaUtils.StartupProfile={self.conform_asset_gamepath(mediaprofile_gamepath)}"
```

<a id="sym-2113927"></a>

## plugin_header_widget_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1527 · function

```
plugin_header_widget_config(cls)
```

AST · строки 1527–1536

```
1528 Операция — """
    Combination of widgets that will be visualized in the plugin header.
    """
1531 Возвращает ( super().plugin_header_widget_config() | PluginHeaderWidgets.OPEN_BUTTON | PluginHeaderWidgets.CHANGELIST_LABEL | PluginHeaderWidgets.AUTOJOIN_MU )
```

<a id="sym-2113928"></a>

## device_widget_registered

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1538 · function

```
device_widget_registered(self, device_widget)
```

AST · строки 1538–1564

```
1539 Операция — ''' Device interface method '''
1541 Вызывает super().device_widget_registered(device_widget)
1544 Записывает в device_widget._device значение self
1546 Вызывает device_widget.signal_exclude_from_build_toggled.connect(self.on_toggle_exclude_from_build)
1548 Вызывает device_widget.signal_exclude_from_insights_toggled.connect(self.on_toggle_exclude_from_insights)
1551 Вызывает device_widget.signal_open_last_log.connect(self.on_open_last_log)
1554 Вызывает device_widget.signal_open_last_trace.connect(self.on_open_last_trace)
1557 Вызывает device_widget.signal_copy_last_launch_command.connect(self.on_copy_last_launch_command)
1560 Вызывает device_widget.signal_start_live_log.connect(self.on_start_live_log)
1562 Вызывает self.update_settings_menu_state()
1564 Вызывает device_widget.autojoin_mu.signal_device_widget_autojoin_mu.connect(self.on_autojoin_mu_ui_change)
```

<a id="sym-2113929"></a>

## on_setting_address_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1566 · function

```
on_setting_address_changed(self, _, new_address)
```

AST · строки 1566–1568

```
1567 Вызывает LOGGER.info(f"Updating address for ListenerClient to {new_address}")
1568 Записывает в self.unreal_client.address значение new_address
```

<a id="sym-2113930"></a>

## on_setting_port_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1570 · function

```
on_setting_port_changed(self, _, new_port)
```

AST · строки 1570–1573

```
1571 Если not DeviceUnreal.csettings['port'].is_overridden(self.name)
1572   Вызывает LOGGER.info(f"Updating port for ListenerClient to {new_port}")
1573   Записывает в self.unreal_client.port значение new_port
```

<a id="sym-2113931"></a>

## on_engine_sync_method_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1575 · function

```
on_engine_sync_method_changed(self, _, engine_sync_method)
```

AST · строки 1575–1582

```
1576 Если engine_sync_method == EngineSyncMethod.Build_Engine.value
1577   Вызывает self.widget.engine_changelist_label.show()
1578   Если not self.is_disconnected
1579     Вызывает self._request_syncstatus()
1580 Иначе
1581   Вызывает self.widget.engine_changelist_label.hide()
1582   Вызывает self.widget.update_build_info(self)
```

<a id="sym-2113932"></a>

## on_setting_exclude_from_build_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1584 · function

```
on_setting_exclude_from_build_changed(self, exclude_from_build)
```

AST · строки 1584–1585

```
1585 Вызывает self.widget.update_exclude_from_build(exclude_from_build, not self.is_disconnected)
```

<a id="sym-2113933"></a>

## on_setting_exclude_from_insights_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1587 · function

```
on_setting_exclude_from_insights_changed(self, exclude_from_insights)
```

AST · строки 1587–1588

```
1588 Записывает в self.widget.exclude_from_insights значение exclude_from_insights
```

<a id="sym-2113934"></a>

## device_osc_port

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1591 · function

```
int device_osc_port(self)
```

AST · строки 1591–1592

```
1592 Возвращает DeviceUnreal.csettings['osc_port'].get_value(self.name)
```

<a id="sym-2113935"></a>

## set_slate

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1594 · function

```
set_slate(self, value)
```

AST · строки 1594–1598

```
1595 Если not self.is_recording_device
1596   Завершает вызов без значения
1598 Вызывает self.send_osc_message(osc.SLATE, value)
```

<a id="sym-2113936"></a>

## set_take

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1600 · function

```
set_take(self, value)
```

AST · строки 1600–1604

```
1601 Если not self.is_recording_device
1602   Завершает вызов без значения
1604 Вызывает self.send_osc_message(osc.TAKE, value)
```

<a id="sym-2113937"></a>

## record_stop

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1606 · function

```
record_stop(self)
```

AST · строки 1606–1610

```
1607 Если not self.is_recording_device
1608   Завершает вызов без значения
1610 Вызывает self.send_osc_message(osc.RECORD_STOP, 1)
```

<a id="sym-2113938"></a>

## _load_local_roles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1612 · function

```
_load_local_roles(self)
```

AST · строки 1612–1628

```
1613 Операция — '''
    Seed the selectable roles from the local copy of the project so the
    Settings dropdown is populated before this device has connected.

    The listener remains authoritative: this is skipped while connected,
    and a missing local file leaves any previously received roles intact.
    '''
1620 Если self.unreal_client.is_connected
1621   Завершает вызов без значения
1623 Записывает в roles_filename значение DeviceUnreal.csettings['roles_filename'].get_value(self.name)
1625 Записывает в uproject_path значение CONFIG.UPROJECT_PATH.get_value()
1626 Записывает в tags значение read_local_roles_file(uproject_path, roles_filename)
1627 Если tags is not None
1628   Вызывает self.setting_roles.update_possible_values(tags)
```

<a id="sym-2113939"></a>

## _refresh_roles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1630 · function

```
_refresh_roles(self)
```

AST · строки 1630–1635

```
1631 Операция — ''' Re-read the selectable roles after their location changed. '''
1632 Если self.unreal_client.is_connected
1633   Вызывает self._request_roles_file()
1634 Иначе
1635   Вызывает self._load_local_roles()
```

<a id="sym-2113940"></a>

## _request_roles_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1637 · function

```
_request_roles_file(self)
```

AST · строки 1637–1647

```
1638 Записывает в roles_filename значение DeviceUnreal.csettings["roles_filename"].get_value(self.name)
1639 Если not roles_filename
1640   Вызывает LOGGER.warning(f'{self.name}: Roles filename is unset; not requesting')
1641   Завершает вызов без значения
1643 Обновляет uproject_path операцией : str = с CONFIG.UPROJECT_PATH.get_value(self.name).replace('"', '')
1644 Записывает в uproject_dir значение os.path.dirname(uproject_path)
1645 Записывает в roles_file_path значение os.path.join(uproject_dir, "Config", "Tags", roles_filename)
1646 Записывает в _, msg значение message_protocol.create_copy_file_from_listener_message(roles_file_path)
1647 Вызывает self.unreal_client.send_message(msg)
```

<a id="sym-2113941"></a>

## _request_version_files

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1649 · function

```
_request_version_files(self)
```

AST · строки 1649–1676

```
1650 Операция — '''
    Requests the Build.version, UnrealEditor.version and $(Proj)Editor.target files.
    On success, _on_receive_version_file is called with the file content.
    '''
1654 Записывает в engine_dir значение CONFIG.ENGINE_DIR.get_value(self.name)
1655 Записывает в uproj_path значение CONFIG.UPROJECT_PATH.get_value(self.name)
1656 Записывает в proj_dir значение os.path.dirname(uproj_path)
1657 Записывает в platform_dir значение self.platform_binary_directory
1659 Записывает в proj_name, _ значение os.path.splitext(os.path.basename(uproj_path))
1660 Записывает в editor_target значение DeviceUnreal.csettings['editor_target_override'].get_value()
1661 Если not editor_target
1662   Записывает в editor_target значение f'{proj_name}Editor'
1664 Записывает в build_version_path значение os.path.join(engine_dir, 'Build', 'Build.version')
1665 Записывает в _, msg значение message_protocol.create_copy_file_from_listener_message(build_version_path)
1666 Вызывает self.unreal_client.send_message(msg)
1668 Записывает в editor_version_path значение os.path.join(engine_dir, 'Binaries', platform_dir, 'UnrealEditor.version')
1670 Записывает в _, msg значение message_protocol.create_copy_file_from_listener_message(editor_version_path)
1671 Вызывает self.unreal_client.send_message(msg)
1673 Записывает в proj_target_path значение os.path.join(proj_dir, 'Binaries', platform_dir, f'{editor_target}.target')
1675 Записывает в _, msg значение message_protocol.create_copy_file_from_listener_message(proj_target_path)
1676 Вызывает self.unreal_client.send_message(msg)
```

<a id="sym-2113942"></a>

## _request_syncstatus

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1678 · function

```
_request_syncstatus(self)
```

AST · строки 1678–1739

```
1679 Если not CONFIG.P4_ENABLED.get_value()
1680   Завершает вызов без значения
1682 Записывает в project_path значение CONFIG.UPROJECT_PATH.get_value(self.name)
1683 Записывает в engine_dir значение CONFIG.ENGINE_DIR.get_value(self.name)
1684 Записывает в workspace значение CONFIG.SOURCE_CONTROL_WORKSPACE.get_value(self.name)
1685 Записывает в project_workspace значение CONFIG.PROJECT_WORKSPACE.get_value(self.name)
1687 Записывает в syncstatus_args значение [ f'"{self.sbl_helper_path}"', 'syncstatus', f'--project="{project_path}"', ]
1693 Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
1694   Вызывает syncstatus_args.append(f'--engine-dir="{engine_dir}"')
1696 Если workspace
1697   Вызывает syncstatus_args.append(f'--p4client={workspace}')
1699 Если project_workspace
1700   Вызывает syncstatus_args.append(f'--p4client-project={project_workspace}')
1702 Если DeviceUnreal.csettings['use_sync_filters'].get_value()
1703   Записывает в include_str значение ''
1704   Записывает в custom_view_str значение self.csettings['custom_sync_view'].get_value()
1706   Обновляет incl_categories операцией : list[SyncCategoryOption] = с self.csettings[ 'included_sync_categories'].get_value()
1708   Если incl_categories
1709     Вызывает incl_categories.sort(key=lambda cat: str(cat.catid))
1710     Записывает в include_str значение ','.join(str(cat.catid) for cat in incl_categories)
1711     Вызывает syncstatus_args.append(f'--include-categories="{include_str}"')
1713   Если custom_view_str
1714     Вызывает syncstatus_args.append(f'--custom-view="{custom_view_str}"')
1716 Записывает в program_name значение UnrealJobs.SyncStatus.value
1718 Записывает в working_dir значение os.path.dirname(CONFIG.UPROJECT_PATH.get_value(self.name))
1720 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=self.python_path, prog_args=' '.join(syncstatus_args), prog_name=program_name, caller=self.name, working_dir=working_dir, update_clients_with_stdout=False, combined_stdout_stderr=False, hide=True, )
1731 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
```

<a id="sym-2113943"></a>

## connect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1742 · function

```
connect_listener(self)
```

AST · строки 1742–1754

```
1743 Операция — ''' Connects to the listener '''
1745 Если threading.current_thread() is not threading.main_thread()
1746   Вызывает QtCore.QMetaObject.invokeMethod( self, 'connect_listener', QtCore.Qt.QueuedConnection)
1748   Завершает вызов без значения
1754 Вызывает self.unreal_client.connect()
```

<a id="sym-2113944"></a>

## _on_listener_connection_failed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1757 · function

```
_on_listener_connection_failed(self)
```

AST · строки 1757–1758

```
1758 Вызывает self.device_qt_handler.signal_device_connect_failed.emit(self)
```

<a id="sym-2113945"></a>

## disconnect_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1761 · function

```
disconnect_listener(self)
```

AST · строки 1761–1775

```
1762 Операция — ''' Disconnects from the listener '''
1764 Если threading.current_thread() is not threading.main_thread()
1765   Вызывает QtCore.QMetaObject.invokeMethod( self, 'disconnect_listener', QtCore.Qt.QueuedConnection)
1767   Завершает вызов без значения
1770 Если self.process_log_files
1771   Вызывает LOGGER.info(f"Clearing log file tracking for {len(self.process_log_files)} processes on disconnect")
1772   Вызывает self.process_log_files.clear()
1774 Вызывает super().disconnect_listener()
1775 Вызывает self.unreal_client.disconnect()
```

<a id="sym-2113946"></a>

## _remote_path_uses_windows_separators

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1777 · function

```
bool _remote_path_uses_windows_separators(self)
```

AST · строки 1777–1783

```
1778 Операция — ''' True for Win64 remotes, and pre-connection (when the remote's platform isn't yet known) to preserve prior behavior on Windows
    hosts. Use posixpath join when this is False so forward slashes
    are preserved in paths sent to a Linux/Mac remote.
    '''
1783 Возвращает self.platform_binary_directory in ('', 'Win64')
```

<a id="sym-2113947"></a>

## python_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1786 · function

```
str python_path(self)
```

AST · строки 1786–1794

```
1787 Записывает в engine_dir значение CONFIG.ENGINE_DIR.get_value(self.name)
1788 Если self._remote_path_uses_windows_separators()
1789   Возвращает os.path.normpath(os.path.join( engine_dir, 'Binaries', 'ThirdParty', 'Python3', self.platform_binary_directory or 'Win64', 'python.exe'))
1792 Возвращает posixpath.join( engine_dir, 'Binaries', 'ThirdParty', 'Python3', self.platform_binary_directory, 'bin', 'python3')
```

<a id="sym-2113948"></a>

## sbl_helper_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1797 · function

```
str sbl_helper_path(self)
```

AST · строки 1797–1805

```
1798 Записывает в engine_dir значение CONFIG.ENGINE_DIR.get_value(self.name)
1799 Если self._remote_path_uses_windows_separators()
1800   Возвращает os.path.normpath(os.path.join( engine_dir, 'Plugins', 'VirtualProduction', 'Switchboard', 'Source', 'Switchboard', 'sbl_helper.py'))
1803 Возвращает posixpath.join( engine_dir, 'Plugins', 'VirtualProduction', 'Switchboard', 'Source', 'Switchboard', 'sbl_helper.py')
```

<a id="sym-2113949"></a>

## sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1807 · function

```
Optional[uuid.UUID] sync( self, engine_cl: Optional[int | str], project_cl: Optional[int | str], puuid_dependency: Optional[uuid.UUID] = None )
```

AST · строки 1807–1989

```
1813 Если engine_cl == ''
1814   Записывает в engine_cl значение None
1816 Если project_cl == ''
1817   Записывает в project_cl значение None
1819 Если not engine_cl and not project_cl
1820   Вызывает LOGGER.warning( "Neither project nor engine changelist is selected. " "There is nothing to sync!")
1823   Возвращает None
1825 Если isinstance(engine_cl, str)
1826   Защищённый блок — try
1827     Записывает в engine_cl значение int(engine_cl)
1828     Обработчик исключения — except ValueError
1829       Вызывает LOGGER.error(f'Invalid engine changelist specified for sync: {engine_cl}')
1830       Возвращает None
1832 Если isinstance(project_cl, str)
1833   Защищённый блок — try
1834     Записывает в project_cl значение int(project_cl)
1835     Обработчик исключения — except ValueError
1836       Вызывает LOGGER.error(f'Invalid project changelist specified for sync: {project_cl}')
1837       Возвращает None
1839 Цикл — for device in self.devices_sharing_workspace()
1840   Если device.status >= DeviceStatus.OPEN
1841     Вызывает LOGGER.warning(f'{self.name}: Unable to sync, because another ' f'device ({device.name}) using the same ' 'workspace is already running.')
1844     Возвращает None
1846 Записывает в project_path значение CONFIG.UPROJECT_PATH.get_value(self.name)
1847 Записывает в engine_dir значение CONFIG.ENGINE_DIR.get_value(self.name)
1848 Записывает в workspace значение CONFIG.SOURCE_CONTROL_WORKSPACE.get_value(self.name)
1849 Записывает в project_workspace значение CONFIG.PROJECT_WORKSPACE.get_value(self.name)
1853 Если not engine_cl and project_cl and project_workspace
1854   Записывает в workspace значение project_workspace
1856 Записывает в program_name значение UnrealJobs.Sync.value
1859 Если not puuid_dependency
1860   Защищённый блок — try
1861     Записывает в existing_puuid значение self.program_start_queue.puuid_from_name( program_name)
1863     Вызывает LOGGER.info( f"{self.name}: Already syncing with puuid {existing_puuid}")
1865     Возвращает None
1866     Обработчик исключения — except KeyError
1867       Операция — pass
1869 Записывает в sync_method значение CONFIG.ENGINE_SYNC_METHOD.get_value()
1870 Записывает в generate_proj_files значение sync_method == EngineSyncMethod.Build_Engine.value
1871 Если ENABLE_UGS_SUPPORT
1872   Записывает в sync_precompiled_bins значение sync_method == EngineSyncMethod.Sync_PCBs.value
1873   Записывает в sync_using_ugs значение sync_precompiled_bins or sync_method == EngineSyncMethod.Sync_From_UGS.value
1875 Записывает в project_name значение os.path.basename(os.path.dirname(project_path))
1876 Вызывает LOGGER.info( f"{self.name}: Queuing sync for project {project_name} " f"(revisions: engine={engine_cl}, project={project_cl})")
1880 Записывает в sync_args значение [ f'"{self.sbl_helper_path}"', # '--log-level=DEBUG', 'sync', f'--project="{project_path}"', ]
1887 Если engine_cl
1888   Вызывает sync_args.append(f'--engine-dir="{engine_dir}"')
1890 Если not DeviceUnreal.csettings['use_fast_sync'].get_value()
1891   Вызывает sync_args.append('--no-fast-sync')
1893 Записывает в sync_args значение ' '.join(sync_args)
1895 Если workspace
1896   Обновляет sync_args операцией += с f' --p4client={workspace}'
1898 Если engine_cl
1899   Обновляет sync_args операцией += с f' --engine-cl={engine_cl}'
1900   Записывает в self.inflight_engine_cl значение engine_cl
1901 Иначе
1902   Записывает в self.inflight_engine_cl значение None
1904 Если project_cl
1905   Обновляет sync_args операцией += с f' --project-cl={project_cl} --clobber-project'
1906   Записывает в self.inflight_project_cl значение project_cl
1907 Иначе
1908   Записывает в self.inflight_project_cl значение None
1910 Если generate_proj_files
1911   Обновляет sync_args операцией += с ' --generate'
1913 Если DeviceUnreal.csettings['use_sync_filters'].get_value()
1914   Записывает в include_str значение ''
1915   Записывает в custom_view_str значение self.csettings['custom_sync_view'].get_value()
1917   Обновляет incl_categories операцией : list[SyncCategoryOption] = с self.csettings[ 'included_sync_categories'].get_value()
1919   Если incl_categories
1920     Вызывает incl_categories.sort(key=lambda cat: str(cat.catid))
1921     Записывает в include_str значение ','.join(str(cat.catid) for cat in incl_categories)
1922     Обновляет sync_args операцией += с f' --include-categories="{include_str}"'
1924   Если custom_view_str
1925     Обновляет sync_args операцией += с f' --custom-view="{custom_view_str}"'
1931   Записывает в new_hash_input_bytes значение bytearray()
1932   Вызывает new_hash_input_bytes.extend(include_str.encode('utf-8'))
1933   Вызывает new_hash_input_bytes.extend(custom_view_str.encode('utf-8'))
1934   Записывает в new_hash значение hashlib.sha1(new_hash_input_bytes).hexdigest()
1935   Записывает в prev_hash значение self.last_sync_filter_hash.get_value()
1936   Если new_hash != prev_hash
1937     Вызывает LOGGER.info( f'Filter has changed ({prev_hash} -> {new_hash}); ' 'finding files in workspace that need to be removed.')
1940     Обновляет sync_args операцией += с ' --remove-excluded-workspace-files'
1944     Вызывает self.last_sync_filter_hash.update_value('INVALID')
1945     Записывает в self.inflight_sync_hash значение new_hash
1947 Если ENABLE_UGS_SUPPORT
1948   Если sync_using_ugs
1949     Обновляет sync_args операцией += с ' --use-ugs'
1950     Если self.unrealgamesync_lib_dir_setting
1951       Обновляет sync_args операцией += с f' --ugs-lib-dir={self.unrealgamesync_lib_dir_setting}'
1953   Если sync_precompiled_bins
1954     Обновляет sync_args операцией += с ' --use-pcbs'
1958     Записывает в _, msg значение message_protocol.create_free_listener_bin_message()
1959     Вызывает self.unreal_client.send_message(msg)
1961 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=self.python_path, prog_args=sync_args, prog_name=program_name, caller=self.name, working_dir=os.path.dirname( CONFIG.UPROJECT_PATH.get_value(self.name)), update_clients_with_stdout=True, hide=True, )
1972 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=puuid_dependency, puuid=puuid, msg_to_unreal_client=msg, launch_fn=lambda: LOGGER.info( f"{self.name}: Sending sync command: " f"{self.python_path} {sync_args}") ), unreal_client=self.unreal_client, )
1985 Цикл — for device in self.devices_sharing_workspace()
1986   Если device.status != DeviceStatus.SYNCING
1987     Записывает в device.status значение DeviceStatus.SYNCING
1989 Возвращает puuid
```

<a id="sym-2113950"></a>

## build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 1991 · function

```
build(self)
```

AST · строки 1991–2032

```
1992 Если self.exclude_from_build.get_value()
1993   Завершает вызов без значения
1998 Цикл — for device in self.devices_sharing_workspace()
1999   Если device.status >= DeviceStatus.BUILDING
2000     Вызывает LOGGER.warning(f'{self.name}: Unable to build, because ' f'another device ({device.name}) using the ' 'same workspace is already running/building.')
2003     Завершает вызов без значения
2005 Записывает в program_name значение UnrealJobs.BuildProject.value
2008 Защищённый блок — try
2009   Записывает в existing_puuid значение self.program_start_queue.puuid_from_name(program_name)
2010   Вызывает LOGGER.info(f"{self.name}: Already building with puuid {existing_puuid}")
2011   Завершает вызов без значения
2012   Обработчик исключения — except KeyError
2013     Операция — pass
2016 Записывает в sync_puuid значение None
2018 Защищённый блок — try
2019   Записывает в sync_puuid значение self.program_start_queue.puuid_from_name(UnrealJobs.Sync.value)
2020   Обработчик исключения — except KeyError
2021     Операция — pass
2023 Если sync_puuid
2024   Вызывает LOGGER.debug(f"{self.name} Queuing build after sync with puuid {sync_puuid}")
2027 Записывает в puuid_dependency значение sync_puuid
2031 Цикл — for device in self.devices_sharing_workspace(only_connected=False)
2032   Записывает в puuid_dependency значение device._queue_all_builds(self, puuid_dependency)
```

<a id="sym-2113951"></a>

## _queue_all_builds

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2034 · function

```
uuid.UUID|None _queue_all_builds( self, requesting_device: DeviceUnreal, puuid_dependency: uuid.UUID | None = None, )
```

AST · строки 2034–2076

```
2039 Операция — '''
    Customization point for derived classes to customize build actions.

    The passed-in `requesting_device` may be a different device, sharing our workspace, to use as a proxy.

    Adding "redundant" actions should be safe; `_queue_build` (and subsequently the various `_build_*` wrapper
    methods) will early out when attempting to queue a second build with the same name.
    '''
2048 Если (self.is_designated_local_builder() and CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value)
2051   Если CONFIG.MUSERVER_AUTO_BUILD.get_value()
2052     Если DeviceUnreal.mu_server.is_running()
2053       Записывает в mb_ret значение QtWidgets.QMessageBox.question( None, 'Terminate multi-user server?', 'The multi-user server is currently running. ' 'Would you like to terminate it so that it can be ' 'updated by the build?', QtWidgets.QMessageBox.Yes | QtWidgets.QMessageBox.No)
2060       Если mb_ret == QtWidgets.QMessageBox.Yes
2061         Вызывает DeviceUnreal.mu_server.process.kill()
2063     Записывает в puuid_dependency значение requesting_device._build_mu_server(puuid_dependency)
2064     Записывает в puuid_dependency значение requesting_device._build_mu_slate_server(puuid_dependency)
2073 Записывает в puuid_dependency значение requesting_device._build_shadercompileworker(puuid_dependency)
2074 Записывает в puuid_dependency значение requesting_device._build_project(puuid_dependency)
2076 Возвращает puuid_dependency
```

<a id="sym-2113952"></a>

## target_platform

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2079 · function

```
str target_platform(self)
```

AST · строки 2079–2082

```
2080 Операция — ''' Returns the Unreal target platform name for e.g. build actions '''
2082 Возвращает self.platform_binary_directory
```

<a id="sym-2113953"></a>

## _get_editor_target_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2084 · function

```
Optional[str] _get_editor_target_name(self)
```

AST · строки 2084–2170

```
2085 Операция — ''' Attempts to find the specific editor target name for the project, mimicking UGS.

    Uses hierarchical detection of the editor target:

        Priority 1: Config/DefaultEngine.ini
        Priotity 2: Source/{PROJECT}Editor.Target.cs
        Priority 3: Source/*Editor.Target.cs

    If not found, we expect the caller to use -Target=Editor in the UGS command line.

    Returns the full editor target name, or None if not found.
    '''
2098 Записывает в uproject_path значение CONFIG.UPROJECT_PATH.get_value(self.name)
2100 Если not uproject_path
2101   Возвращает None
2103 Защищённый блок — try
2104   Записывает в uproject_file значение pathlib.Path(uproject_path)
2105   Если not uproject_file.exists()
2106     Возвращает None
2108   Записывает в project_name значение uproject_file.stem
2113   Записывает в config_dir значение uproject_file.parent / 'Config'
2114   Записывает в engine_ini_path значение config_dir / 'DefaultEngine.ini'
2116   Если engine_ini_path.exists()
2117     Защищённый блок — try
2118       Записывает в parser значение ugs_utils.IniParser()
2119       В контексте — with open(engine_ini_path, 'r', encoding='utf-8') as f
2120         Вызывает parser.read_file(f)
2122       Записывает в default_target значение parser.try_get_raw('/Script/BuildSettings.BuildSettings', 'DefaultEditorTarget')
2124       Если default_target
2125         Вызывает LOGGER.debug(f"{self.name}: Found DefaultEditorTarget '{default_target}' in DefaultEngine.ini")
2126         Возвращает default_target
2128       Обработчик исключения — except Exception as e
2129         Вызывает LOGGER.warning(f"{self.name}: Failed to parse DefaultEngine.ini: {e}")
2133   Записывает в source_dir значение uproject_file.parent / 'Source'
2136   Если not source_dir.exists()
2137     Возвращает None
2139   Записывает в file_suffix значение '.Target.cs'
2140   Записывает в expected_target_file значение source_dir / f"{project_name}Editor{file_suffix}"
2142   Если expected_target_file.exists()
2143     Записывает в target_name значение f"{project_name}Editor"
2144     Вызывает LOGGER.debug(f"{self.name}: Found project-specific editor target: {target_name}")
2145     Возвращает target_name
2149   Записывает в editor_targets значение list(source_dir.glob(f'*Editor{file_suffix}'))
2151   Если len(editor_targets) == 1
2152     Записывает в target_file значение editor_targets[0]
2153     Записывает в target_name значение target_file.name[:-len(file_suffix)]
2154     Вызывает LOGGER.debug(f"{self.name}: Found single editor target: {target_name}")
2155     Возвращает target_name
2157   Иначе, если len(editor_targets) > 1
2161     Записывает в target_names значение [f.name[:-len(file_suffix)] for f in editor_targets]
2163     Вызывает LOGGER.warning( f"{self.name}: Multiple editor targets found but no DefaultEditorTarget configured: {target_names}" )
2167   Обработчик исключения — except Exception as e
2168     Вызывает LOGGER.warning(f"{self.name}: Failed to detect editor target name: {e}")
2170 Возвращает None
```

<a id="sym-2113954"></a>

## _build_project

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2172 · function

```
uuid.UUID|None _build_project(self, puuid_dependency: Optional[uuid.UUID] = None)
```

AST · строки 2172–2191

```
2178 Записывает в editor_target значение self._get_editor_target_name()
2180 Если editor_target
2181   Записывает в ubt_args значение ( f'{editor_target} {self.target_platform} Development ' f'-project="{CONFIG.UPROJECT_PATH.get_value(self.name)}" ' '-Progress -NoHotReloadFromIDE')
2185 Иначе
2186   Записывает в ubt_args значение ( f'{self.target_platform} Development ' f'-project="{CONFIG.UPROJECT_PATH.get_value(self.name)}" ' '-TargetType=Editor -Progress -NoHotReloadFromIDE')
2191 Возвращает self._queue_build('project', ubt_args, puuid_dependency)
```

<a id="sym-2113955"></a>

## _build_mu_server

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2193 · function

```
uuid.UUID|None _build_mu_server(self, puuid_dependency: Optional[uuid.UUID] = None)
```

AST · строки 2193–2195

```
2194 Записывает в ubt_args значение f'UnrealMultiUserServer {self.target_platform} Development -Progress'
2195 Возвращает self._queue_build('mu_server', ubt_args, puuid_dependency)
```

<a id="sym-2113956"></a>

## _build_mu_slate_server

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2197 · function

```
uuid.UUID|None _build_mu_slate_server(self, puuid_dependency: Optional[uuid.UUID] = None)
```

AST · строки 2197–2199

```
2198 Записывает в ubt_args значение f'UnrealMultiUserSlateServer {self.target_platform} Development -Progress'
2199 Возвращает self._queue_build('mu_slate_server', ubt_args, puuid_dependency)
```

<a id="sym-2113957"></a>

## _build_listener

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2201 · function

```
uuid.UUID|None _build_listener(self, puuid_dependency: Optional[uuid.UUID] = None)
```

AST · строки 2201–2203

```
2202 Записывает в ubt_args значение f'SwitchboardListener {self.target_platform} Development -Progress'
2203 Возвращает self._queue_build('listener', ubt_args, puuid_dependency)
```

<a id="sym-2113958"></a>

## _build_shadercompileworker

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2205 · function

```
uuid.UUID|None _build_shadercompileworker(self, puuid_dependency: Optional[uuid.UUID] = None)
```

AST · строки 2205–2207

```
2206 Записывает в ubt_args значение f'ShaderCompileWorker {self.target_platform} Development -Progress'
2207 Возвращает self._queue_build('shadercw', ubt_args, puuid_dependency)
```

<a id="sym-2113959"></a>

## _queue_build

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2209 · function

```
uuid.UUID|None _queue_build( self, program_name_suffix: str, ubt_args: str, puuid_dependency: Optional[uuid.UUID] = None, )
```

AST · строки 2209–2269

```
2215 Операция — '''
    Adds a UBT invocation to the queue as "build_{program_name_suffix}",
    but only if an entry with that name does not already exist.

    If no new build was queued, returns the `puuid_dependency` which was
    passed in, in order to make chaining calls more convenient.
    '''
2223 Записывает в program_name значение f"{UnrealJobs.BuildPrefix.value}{program_name_suffix}"
2225 Защищённый блок — try
2226   Записывает в existing_puuid значение self.program_start_queue.puuid_from_name(program_name)
2227   Вызывает LOGGER.debug(f'{self.name}: Not queuing {program_name}; exists as {existing_puuid}')
2228   Возвращает puuid_dependency
2229   Обработчик исключения — except KeyError
2230     Операция — pass
2232 Записывает в engine_path значение CONFIG.ENGINE_DIR.get_value(self.name)
2233 Если self.target_platform.lower().startswith('win')
2234   Записывает в ubt_path значение os.path.join(engine_path, 'Build', 'BatchFiles', 'Build.bat')
2236 Иначе
2237   Записывает в ubt_path значение posixpath.join(engine_path, 'Build', 'BatchFiles', 'Linux', 'Build.sh')
2240 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=ubt_path, prog_args=ubt_args, prog_name=program_name, caller=self.name, update_clients_with_stdout=True, hide=True, )
2249 Вложенное определение — def launch_fn():
2258 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=puuid_dependency, puuid=puuid, msg_to_unreal_client=msg, launch_fn=launch_fn, ), unreal_client=self.unreal_client, )
2269 Возвращает puuid
```

<a id="sym-2113960"></a>

## _queue_build::launch_fn

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2249 · function

```
_queue_build::launch_fn()
```

AST · строки 2249–2255

```
2250 Вызывает LOGGER.info( f"{self.name}: Sending {program_name} command: " f"{ubt_path} {ubt_args}")
2254 Цикл — for device in self.devices_sharing_workspace()
2255   Записывает в device.status значение DeviceStatus.BUILDING
```

<a id="sym-2113961"></a>

## close

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2271 · function

```
close(self, force=False, soft_kill_timeout=None)
```

AST · строки 2271–2286

```
2273 Записывает в unreal_puuids значение self.program_start_queue.running_puuids_named(UnrealJobs.Unreal.value)
2276 Если soft_kill_timeout is None
2277   Записывает в soft_kill_timeout значение DeviceUnreal.csettings['soft_kill_timeout'].get_value(self.name)
2279 Цикл — for unreal_puuid in unreal_puuids
2280   Записывает в _, msg значение message_protocol.create_kill_process_message(unreal_puuid, soft_kill_timeout)
2281   Вызывает self.unreal_client.send_message(msg)
2283 Если not len(unreal_puuids)
2284   Записывает в self.status значение DeviceStatus.CLOSED
2285 Иначе
2286   Записывает в self.status значение DeviceStatus.CLOSING
```

<a id="sym-2113962"></a>

## disable_fso

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2288 · function

```
disable_fso(self)
```

AST · строки 2288–2301

```
2289 Операция — ''' Tries to disable Full Screen Optimizations on the remote UnrealEditor.exe executable '''
2290 Записывает в unreals значение self.program_start_queue.running_programs_named(UnrealJobs.Unreal.value)
2292 Если not len(unreals)
2293   Завершает вызов без значения
2295 Записывает в puuid значение unreals[0].puuid
2297 Если not puuid
2298   Завершает вызов без значения
2300 Записывает в _, msg значение message_protocol.create_fixExeFlags_message(puuid)
2301 Вызывает self.unreal_client.send_message(msg)
```

<a id="sym-2113963"></a>

## minimize_windows

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2303 · function

```
minimize_windows(self)
```

AST · строки 2303–2309

```
2304 Операция — ''' Tries to minimize all windows. Windows-only; no-op elsewhere. '''
2305 Если self.platform_binary_directory != 'Win64'
2306   Завершает вызов без значения
2308 Записывает в _, msg значение message_protocol.create_minimize_windows_message()
2309 Вызывает self.unreal_client.send_message(msg)
```

<a id="sym-2113964"></a>

## executable_filename

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2312 · function

```
executable_filename(self)
```

AST · строки 2312–2313

```
2313 Возвращает DeviceUnreal.csettings['ue_exe'].get_value()
```

<a id="sym-2113965"></a>

## extra_cmdline_args_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2316 · function

```
str extra_cmdline_args_setting(self)
```

AST · строки 2316–2318

```
2317 Возвращает DeviceUnreal.csettings[ 'command_line_arguments'].get_value(self.name)
```

<a id="sym-2113966"></a>

## udpmessaging_unicast_endpoint_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2321 · function

```
str udpmessaging_unicast_endpoint_setting(self)
```

AST · строки 2321–2323

```
2322 Возвращает DeviceUnreal.csettings[ 'udpmessaging_unicast_endpoint'].get_value(self.name)
```

<a id="sym-2113967"></a>

## udpmessaging_extra_static_endpoints_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2326 · function

```
str udpmessaging_extra_static_endpoints_setting(self)
```

AST · строки 2326–2328

```
2327 Возвращает DeviceUnreal.csettings[ 'udpmessaging_extra_static_endpoints'].get_value(self.name)
```

<a id="sym-2113968"></a>

## unrealgamesync_lib_dir_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2331 · function

```
str unrealgamesync_lib_dir_setting(self)
```

AST · строки 2331–2333

```
2332 Возвращает DeviceUnreal.csettings[ 'unrealgamesync_lib_dir'].get_value(self.name)
```

<a id="sym-2113969"></a>

## generate_unreal_exe_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2335 · function

```
generate_unreal_exe_path(self)
```

AST · строки 2335–2349

```
2340 Записывает в engine_dir значение CONFIG.ENGINE_DIR.get_value(self.name)
2341 Если self._remote_path_uses_windows_separators()
2342   Возвращает CONFIG.engine_exe_path(engine_dir, self.executable_filename)
2344 Записывает в exe_basename значение self.executable_filename
2345 Если exe_basename.lower().endswith('.exe')
2346   Записывает в exe_basename значение exe_basename[:-len('.exe')]
2347 Возвращает posixpath.join( engine_dir, 'Binaries', self.platform_binary_directory, exe_basename)
```

<a id="sym-2113970"></a>

## any_devices_have_roles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2352 · function

```
any_devices_have_roles()
```

AST · строки 2352–2357

```
2353 Записывает в device_list значение DeviceUnreal.active_unreal_devices
2354 Цикл — for device in device_list
2355   Если len(device.get_vproles()[0])
2356     Возвращает True
2357 Возвращает False
```

<a id="sym-2113971"></a>

## get_vproles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2359 · function

```
get_vproles(self)
```

AST · строки 2359–2370

```
2360 Операция — ''' Gets selected vp roles that are also present in the ini file
    Also returns any selected vp roles that are not in the ini file.
    '''
2364 Записывает в vproles значение self.setting_roles.get_value()
2365 Записывает в missing_roles значение [ role for role in vproles if role not in self.setting_roles.possible_values]
2368 Записывает в vproles значение [role for role in vproles if role not in missing_roles]
2370 Возвращает vproles, missing_roles
```

<a id="sym-2113972"></a>

## udpmessaging_multicast_endpoint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2373 · function

```
str udpmessaging_multicast_endpoint(self)
```

AST · строки 2373–2377

```
2374 Записывает в device_multicast значение DeviceUnreal.csettings[ 'udpmessaging_multicast_endpoint'].get_value().strip()
2376 Возвращает DeviceUnreal.csettings[ 'udpmessaging_multicast_endpoint'].get_value().strip()
```

<a id="sym-2113973"></a>

## get_muserver_endpoint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2380 · function

```
str get_muserver_endpoint(cls)
```

AST · строки 2380–2386

```
2381 Записывает в setting_val значение CONFIG.MUSERVER_ENDPOINT.get_value().strip()
2382 Если setting_val
2383   Возвращает sb_utils.expand_endpoint(setting_val, SETTINGS.ADDRESS.get_value().strip())
2385 Иначе
2386   Возвращает ''
```

<a id="sym-2113974"></a>

## udpmessaging_unicast_endpoint

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2389 · function

```
str udpmessaging_unicast_endpoint(self)
```

AST · строки 2389–2394

```
2390 Записывает в setting_val значение self.udpmessaging_unicast_endpoint_setting.strip()
2391 Если setting_val
2392   Возвращает sb_utils.expand_endpoint(setting_val, self.address)
2393 Иначе
2394   Возвращает ''
```

<a id="sym-2113975"></a>

## build_udpmessaging_static_endpoint_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2396 · function

```
list[str] build_udpmessaging_static_endpoint_list(self)
```

AST · строки 2396–2410

```
2397 Обновляет endpoints операцией : list[str] = с []
2400 Если CONFIG.MUSERVER_AUTO_ENDPOINT.get_value()
2401   Вызывает endpoints.append(DeviceUnreal.get_muserver_endpoint())
2404 Обновляет extra_endpoints операцией = \ с self.udpmessaging_extra_static_endpoints_setting.split(',')
2406 Вызывает endpoints.extend(endpoint.strip() for endpoint in extra_endpoints)
2408 Записывает в endpoints значение list(filter(None, endpoints))
2410 Возвращает endpoints
```

<a id="sym-2113976"></a>

## build_udpmessaging_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2412 · function

```
list[str] build_udpmessaging_args(self)
```

AST · строки 2412–2427

```
2413 Обновляет args операцией : list[str] = с []
2414 Если self.udpmessaging_multicast_endpoint
2415   Записывает в server_mc значение CONFIG.MUSERVER_MULTICAST_ENDPOINT.get_value().strip()
2416   Если server_mc != self.udpmessaging_multicast_endpoint
2417     Вызывает LOGGER.warning(f"{self.name} contains a multicast endpoint ('{self.udpmessaging_multicast_endpoint}') that does not match configured value on Multi-user server ('{server_mc}').")
2418   Вызывает args.append(f'-UDPMESSAGING_TRANSPORT_MULTICAST="{self.udpmessaging_multicast_endpoint}"')
2420 Если self.udpmessaging_unicast_endpoint
2421   Вызывает args.append(f'-UDPMESSAGING_TRANSPORT_UNICAST="{self.udpmessaging_unicast_endpoint}"')
2423 Записывает в static_endpoints значение self.build_udpmessaging_static_endpoint_list()
2424 Если len(static_endpoints) > 0
2425   Вызывает args.append(f'-UDPMESSAGING_TRANSPORT_STATIC="{",".join(static_endpoints)}"')
2427 Возвращает args
```

<a id="sym-2113977"></a>

## get_utrace_filepath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2429 · function

```
get_utrace_filepath(self)
```

AST · строки 2429–2430

```
2430 Возвращает self.get_remote_log_path() / f'{self.name}_{self.runtime_str}.utrace'
```

<a id="sym-2113978"></a>

## add_or_override_cvars

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2433 · function

```
add_or_override_cvars(cvars:list[str], new_cvars:list[str])
```

AST · строки 2433–2458

```
2434 Операция — ''' Adds new cvars, or overrides values if already existing.

    Args:
        cvars     : Cvars to be overridden
        new_cvars : Cvars to override or add

    Returns:
        list[str]: Resulting list of cvars.
    '''
2444 Записывает в cvars_map значение OrderedDict()
2446 Цикл — for cvar in cvars + new_cvars
2448   Записывает в parts значение cvar.strip().split('=')
2450   Если len(parts) != 2
2451     Переходит к следующей итерации — continue
2453   Записывает в name значение parts[0]
2454   Записывает в value значение parts[1]
2456   Записывает в cvars_map[name.lower()] значение (name,value)
2458 Возвращает [f'{cvar[0]}={cvar[1]}' for cvar in cvars_map.values()]
```

<a id="sym-2113979"></a>

## conform_dpcvars

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2460 · function

```
list[str] conform_dpcvars(self, cvars: list[str])
```

AST · строки 2460–2497

```
2461 Операция — ''' Conforms input cvar to expected format for command line (key=value)
    It will allow the user to separate key/value using space(s), like one would in Unreal's command input field. '''
2464 Записывает в ocvars значение []
2466 Записывает в disallowed_chars значение [ ',', # Comma is used as a dpcvar delimiter. ]
2470 Цикл — for cvar in cvars: # remove extra spaces
2472   Записывает в cvar значение cvar.strip()
2475   Записывает в match значение re.split(r'\s*=\s*|\s{1,}', cvar, maxsplit=1)
2477   Если len(match) != 2
2478     Вызывает LOGGER.warning(f"Ignored cvar '{cvar}' because it could not be parsed")
2479     Переходит к следующей итерации — continue
2481   Записывает в key, value значение match
2484   Если not key or not value
2485     Вызывает LOGGER.warning(f"Ignored cvar '{cvar}' because it has an empty key or value")
2486     Переходит к следующей итерации — continue
2488   Записывает в cvar значение f"{key}={value}"
2491   Если (any(char in cvar for char in disallowed_chars))
2492     Вызывает LOGGER.warning(f"Ignored cvar '{cvar}' because it contained one or more invalid characters ({disallowed_chars})")
2493     Переходит к следующей итерации — continue
2495   Вызывает ocvars.append(cvar)
2497 Возвращает ocvars
```

<a id="sym-2113980"></a>

## generate_unreal_command_line_args

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2499 · function

```
generate_unreal_command_line_args(self, map_name)
```

AST · строки 2499–2658

```
2502 Обновляет args операцией : list[str] = с []
2505 Записывает в dp_cvars значение []
2508 Вызывает args.append(f'"{CONFIG.UPROJECT_PATH.get_value(self.name)}"')
2509 Если map_name
2510   Вызывает args.append(map_name)
2513 Если self.extra_cmdline_args_setting
2514   Вызывает args.append(self.extra_cmdline_args_setting)
2517 Вызывает args.append(f'Log={self.log_filename}')
2520 Если CONFIG.MUSERVER_AUTO_JOIN.get_value() and self.autojoin_mu_server.get_value()
2521   Вызывает args.extend([ '-CONCERTRETRYAUTOCONNECTONERROR', '-CONCERTAUTOCONNECT' ])
2526 Если CONFIG.MUSERVER_FILESHARING_ENABLED.get_value() and CONFIG.MUSERVER_FILESHARING_SRV.get_value()
2527   Записывает в filesharing значение CONFIG.MUSERVER_FILESHARING_SRV.get_value()
2528   Вызывает args.extend([ '-CONCERTFILESHARINGENABLED=1', f'-CONCERTFILESHAREPATH={filesharing}'])
2532 Записывает в mu_server значение switchboard_application.get_multi_user_server_instance()
2533 Вызывает args.extend([ f'-CONCERTSERVER="{mu_server.configured_server_name()}"', f'-CONCERTSESSION="{CONFIG.MUSERVER_SESSION_NAME.get_value()}"', f'-CONCERTDISPLAYNAME="{self.name}"' ])
2540 Если CONFIG.INSIGHTS_TRACE_ENABLE.get_value() and not self.exclude_from_insights.get_value()
2541   Вызывает LOGGER.warning(f"Unreal Insight Tracing is enabled for '{self.name}'. This may affect Unreal Engine performance.")
2542   Записывает в remote_utrace_path значение self.get_utrace_filepath()
2544   Если CONFIG.INSIGHTS_STAT_EVENTS.get_value()
2545     Вызывает args.append('-statnamedevents')
2547   Вызывает args.extend([ f'-tracefile="{remote_utrace_path}"', f'-trace="{CONFIG.INSIGHTS_TRACE_ARGS.get_value()}"' ])
2553 Записывает в exec_cmds значение DeviceUnreal.csettings["exec_cmds"].get_value(self.name).copy()
2556 Записывает в livelink_preset_gamepath значение DeviceUnreal.csettings["livelink_preset"].get_value(self.name)
2557 Если livelink_preset_gamepath
2558   Вызывает exec_cmds.append(self.exec_command_for_livelink_preset(livelink_preset_gamepath))
2561 Записывает в mediaprofile_gamepath значение DeviceUnreal.csettings["mediaprofile"].get_value(self.name)
2562 Если mediaprofile_gamepath
2563   Вызывает dp_cvars.append(self.dpcvar_for_mediaprofile(mediaprofile_gamepath))
2566 Записывает в exec_cmds значение [cmd for cmd in exec_cmds if len(cmd.strip())]
2567 Если len(exec_cmds)
2568   Записывает в exec_cmds_expanded значение ','.join(exec_cmds)
2569   Вызывает args.append(f'-ExecCmds="{exec_cmds_expanded}"')
2572 Записывает в (supported_roles, unsupported_roles) значение self.get_vproles()
2573 Если supported_roles or DeviceUnreal.any_devices_have_roles()
2574   Вызывает args.append('-VPRole=' + '|'.join(supported_roles))
2576 Если unsupported_roles
2577   Вызывает LOGGER.error( f"{self.name}: Omitted unsupported roles: " f"{'|'.join(unsupported_roles)}")
2582 Записывает в session_id значение DeviceUnreal.csettings["stage_session_id"].get_value()
2583 Если session_id > 0
2584   Вызывает args.append(f'-StageSessionId={session_id}')
2587 Вызывает args.append(f'-StageFriendlyName="{self.name.replace(" ", "_")}"')
2590 Записывает в max_gpu_count значение DeviceUnreal.csettings["max_gpu_count"].get_value(self.name)
2591 Защищённый блок — try
2592   Если int(max_gpu_count) > 1
2593     Вызывает args.append(f'-MaxGPUCount={max_gpu_count}')
2594     Вызывает dp_cvars.append('r.AllowMultiGPUInEditor=1')
2595   Обработчик исключения — except ValueError
2596     Вызывает LOGGER.warning(f"Invalid Number of GPUs '{max_gpu_count}'")
2599 Записывает в slate_allow_throttling значение DeviceUnreal.csettings["slate_allow_throttling"].get_value()
2600 Вызывает dp_cvars.append(f'Slate.bAllowThrottling={int(slate_allow_throttling)}')
2603 Если DeviceUnreal.csettings["force_holdout_if_ndisplay"].get_value(self.name)
2604   Если any(device.device_type == "nDisplay" for device in self.active_unreal_devices)
2605     Вызывает dp_cvars.extend([ 'r.PostProcessing.PropagateAlpha=1', 'r.Deferred.SupportPrimitiveAlphaHoldout=1' ])
2611 Записывает в user_dp_cvars значение self.conform_dpcvars(DeviceUnreal.csettings["dp_cvars"].get_value(self.name))
2612 Записывает в dp_cvars значение self.add_or_override_cvars(dp_cvars, user_dp_cvars)
2615 Если len(dp_cvars)
2616   Вызывает args.append(f'-DPCVars="{",".join(dp_cvars)}"')
2619 Если DeviceUnreal.csettings['auto_decline_package_recovery'].get_value(self.name)
2620   Вызывает args.append('-AutoDeclinePackageRecovery')
2623 Вызывает args.extend(self.build_udpmessaging_args())
2626 Если DeviceUnreal.csettings['disable_ensures'].get_value(self.name)
2627   Вызывает args.append('-handleensurepercent=0')
2630 Записывает в record_on_client значение 'True' if self.is_recording_device else 'False'
2631 Записывает в ini_engine значение ( '-ini:Engine:' '[/Script/ConcertTakeRecorder.ConcertSessionRecordSettings]:' f'LocalSettings=(bRecordOnClient={record_on_client})' )
2636 Вызывает args.append(ini_engine)
2639 Вызывает args.extend([ f'-VPOSCServerAddress={self.address}', f'-VPOSCServerPort={self.device_osc_port}' ])
2645 Вызывает args.append( "-ini:EditorPerProjectUserSettings:" "[/Script/UnrealEd.EditorLoadingSavingSettings]:" "bAutoSaveEnable=False" )
2652 Записывает в logging_args значение DeviceUnreal.csettings['logging'].get_command_line_arg( override_device_name=self.name)
2654 Если logging_args
2655   Вызывает args.append(logging_args)
2658 Возвращает ' '.join(args)
```

<a id="sym-2113981"></a>

## generate_unreal_command_line

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2660 · function

```
generate_unreal_command_line(self, map_name)
```

AST · строки 2660–2663

```
2661 Возвращает ( self.generate_unreal_exe_path(), self.generate_unreal_command_line_args(map_name))
```

<a id="sym-2113982"></a>

## fill_derived_data_cache

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2665 · function

```
fill_derived_data_cache(self, current_level_only=False, program_name=UnrealJobs.BuildDDC.value)
```

AST · строки 2665–2704

```
2666 Обновляет platforms операцией : list[str] = с self.setting_ddc_build_platforms.get_value(self.name)
2667 Если (len(platforms) == 0)
2668   Вызывает LOGGER.error("No platforms selected for fill_derived_data_cache, canceling...")
2669   Возвращает 0
2671 Записывает в separator значение '+'
2672 Записывает в platform_string значение ''
2673 Цикл — for platform in platforms
2674   Обновляет platform_string операцией += с platform + separator
2675 Записывает в platform_string значение platform_string.removesuffix(separator)
2677 Записывает в current_level значение CONFIG.CURRENT_LEVEL
2678 Записывает в current_level_valid значение current_level_only and current_level != None and current_level != DEFAULT_MAP_TEXT
2679 Записывает в map_name значение ' Map=' + current_level if current_level_valid else ''
2681 Записывает в args значение "\"" + CONFIG.UPROJECT_PATH.get_value(self.name) + map_name + "\"" + " -run=DerivedDataCache -TargetPlatform=" + platform_string + " -fill -DDC=CreateInstalledProjectPak"
2682 Вызывает LOGGER.info('Filling ddc with arguments: ' + args)
2684 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=self.generate_unreal_exe_path(), prog_args=args, prog_name=program_name, caller=self.name, update_clients_with_stdout=True, priority_modifier=sb_utils.PriorityModifier.Normal.value, lock_gpu_clock=False, )
2694 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
2704 Возвращает puuid
```

<a id="sym-2113983"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2706 · function

```
launch(self, map_name, program_name=UnrealJobs.Unreal.value)
```

AST · строки 2706–2762

```
2707 Если map_name == DEFAULT_MAP_TEXT
2708   Записывает в map_name значение ''
2710 Если not self.check_settings_valid()
2711   Вызывает LOGGER.error(f"{self.name}: Not launching due to invalid settings")
2712   Вызывает self.widget._close()
2713   Завершает вызов без значения
2716 Если CONFIG.MUSERVER_AUTO_JOIN.get_value() \ and self.autojoin_mu_server.get_value() \ and CONFIG.MUSERVER_AUTO_LAUNCH.get_value()
2719   Вызывает DeviceUnreal.mu_server.launch()
2721 Вызывает self.compute_runtime_str()
2722 Записывает в engine_path, args значение self.generate_unreal_command_line(map_name)
2723 Вызывает LOGGER.info(f"Launching Unreal: {engine_path} {args}")
2725 Записывает в priority_modifier_str значение self.csettings['priority_modifier'].get_value( self.name)
2727 Защищённый блок — try
2728   Записывает в priority_modifier значение sb_utils.PriorityModifier[ priority_modifier_str].value
2730   Обработчик исключения — except KeyError
2731     Вызывает LOGGER.warning( f"Invalid priority_modifier '{priority_modifier_str}', " "defaulting to Normal")
2734     Записывает в priority_modifier значение sb_utils.PriorityModifier.Normal.value
2737 Записывает в args значение args.replace('\r', ' ').replace('\n', ' ')
2739 Вызывает self.last_launch_command.update_value(f'{engine_path} {args}')
2741 Записывает в lock_gpu_clock_csetting значение self.__class__.csettings.get('lock_gpu_clock', None)
2742 Записывает в lock_gpu_clock значение lock_gpu_clock_csetting.get_value() if lock_gpu_clock_csetting else False
2744 Записывает в puuid, msg значение message_protocol.create_start_process_message( prog_path=engine_path, prog_args=args, prog_name=program_name, caller=self.name, update_clients_with_stdout=False, priority_modifier=priority_modifier, lock_gpu_clock=lock_gpu_clock, )
2754 Вызывает self.program_start_queue.add( ProgramStartQueueItem( name=program_name, puuid_dependency=None, puuid=puuid, msg_to_unreal_client=msg, ), unreal_client=self.unreal_client, )
```

<a id="sym-2113984"></a>

## _try_connect_osc

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2764 · function

```
_try_connect_osc(self)
```

AST · строки 2764–2770

```
2765 Если self.status == DeviceStatus.OPEN
2766   Вызывает self.send_osc_message( osc.OSC_ADD_SEND_TARGET, [SETTINGS.ADDRESS.get_value(), CONFIG.OSC_SERVER_PORT.get_value()])
2769 Иначе
2770   Вызывает self.osc_connection_timer.stop()
```

<a id="sym-2113985"></a>

## on_listener_disconnect

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2772 · function

```
on_listener_disconnect(self, unexpected=False, exception=None)
```

AST · строки 2772–2776

```
2773 Вызывает self.program_start_queue.reset()
2775 Если unexpected
2776   Вызывает self.device_qt_handler.signal_device_client_disconnected.emit(self)
```

<a id="sym-2113986"></a>

## do_program_running_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2778 · function

```
do_program_running_update(self, prog)
```

AST · строки 2778–2800

```
2779 Если prog.name == UnrealJobs.Unreal.value
2781   Записывает в self.status значение DeviceStatus.OPEN
2782   Вызывает self.unreal_started_signal.emit()
2784 Иначе, если prog.name.startswith(UnrealJobs.BuildPrefix.value)
2786   Цикл — for device in self.devices_sharing_workspace()
2787     Записывает в device.status значение DeviceStatus.BUILDING
2789 Иначе, если prog.name == UnrealJobs.Sync.value
2791   Цикл — for device in self.devices_sharing_workspace()
2792     Записывает в device.status значение DeviceStatus.SYNCING
2795     Вызывает device.device_qt_handler.signal_device_sync_update.emit(device, "")
2797 Иначе, если prog.name == UnrealJobs.PackageGame.value
2798   Записывает в self.status значение DeviceStatus.PACKAGING
2800 Вызывает self.program_start_queue.update_running_program(prog=prog)
```

<a id="sym-2113987"></a>

## on_program_started

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2802 · function

```
on_program_started(self, message)
```

AST · строки 2802–2854

```
2803 Операция — ''' Handler of the "start program" command '''
2805 Если not message['bAck']
2808   Записывает в puuid значение uuid.UUID(message['puuid'])
2811   Записывает в program_name значение self.program_start_queue.on_program_ended( puuid=puuid, unreal_client=self.unreal_client)
2815   Вызывает LOGGER.error(f"Could not start {program_name}: {message['error']}")
2817   Если program_name == UnrealJobs.Sync.value or program_name.startswith(UnrealJobs.BuildPrefix.value)
2819     Цикл — for device in self.devices_sharing_workspace()
2820       Записывает в device.status значение DeviceStatus.CLOSED
2823       Записывает в device.project_changelist значение device.project_changelist
2824   Иначе
2826     Записывает в self.status значение DeviceStatus.CLOSED
2828   Завершает вызов без значения
2831 Защищённый блок — try
2832   Записывает в process значение message['process']
2833   Обработчик исключения — except KeyError
2834     Вызывает LOGGER.warning( f"{self.name} Received 'on_program_started' " "but no 'process' in the message")
2837     Завершает вызов без значения
2839 Если process['caller'] != self.name
2840   Завершает вызов без значения
2842 Записывает в prog значение ProgramStartQueueItem.from_listener_process(process)
2844 Вызывает LOGGER.info( f"{self.name}: {prog.name} with id {prog.puuid} was " "successfully started")
2849 Вызывает self.program_start_queue.on_program_started(prog=prog)
2852 Вызывает self.do_program_running_update(prog=prog)
2854 Вызывает self._update_widget_classes()
```

<a id="sym-2113988"></a>

## on_unreal_started

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2856 · function

```
on_unreal_started(self)
```

AST · строки 2856–2859

```
2857 Если self.is_recording_device
2858   Записывает в sleep_time_in_ms значение 1000
2859   Вызывает self.osc_connection_timer.start(sleep_time_in_ms)
```

<a id="sym-2113989"></a>

## on_program_ended

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2861 · function

```
on_program_ended(self, message)
```

AST · строки 2861–2907

```
2862 Защищённый блок — try
2863   Записывает в process значение message['process']
2864   Обработчик исключения — except KeyError
2865     Вызывает LOGGER.warning( "Received 'on_program_ended' but no 'process' in the message")
2867     Завершает вызов без значения
2869 Если process['caller'] != self.name
2870   Завершает вызов без значения
2872 Записывает в puuid значение uuid.UUID(process['uuid'])
2873 Записывает в returncode значение message['returncode']
2875 Вложенное определение — def get_stdout_str() -> str:
2879 Вложенное определение — def get_stderr_str() -> str:
2883 Вызывает LOGGER.info( f"{self.name}: Program with id {puuid} exited with " f"returncode {returncode}")
2887 Защищённый блок — try
2888   Записывает в program_name значение self.program_start_queue.on_program_ended( puuid=puuid, unreal_client=self.unreal_client)
2890   Обработчик исключения — except KeyError
2891     Вызывает LOGGER.error( f"{self.name}: on_program_ended with unknown id {puuid}")
2893     Завершает вызов без значения
2896 Если program_name == UnrealJobs.Unreal.value
2897   Записывает в process_uuid_str значение str(puuid)
2898   Если process_uuid_str in self.process_log_files
2899     Вызывает LOGGER.info(f"Removing log file tracking for ended Unreal process {process_uuid_str}")
2900     Операция — del self.process_log_files[process_uuid_str]
2902 Вызывает self.do_program_ended_update( program_name=program_name, returncode=returncode, get_stdout_str=get_stdout_str, get_stderr_str=get_stderr_str, )
```

<a id="sym-2113990"></a>

## on_program_ended::get_stdout_str

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2875 · function

```
str on_program_ended::get_stdout_str()
```

AST · строки 2875–2877

```
2876 Записывает в b64bytes значение base64.b64decode(message['stdoutB64'])
2877 Возвращает b64bytes.decode()
```

<a id="sym-2113991"></a>

## on_program_ended::get_stderr_str

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2879 · function

```
str on_program_ended::get_stderr_str()
```

AST · строки 2879–2881

```
2880 Записывает в b64bytes значение base64.b64decode(message['stderrB64'])
2881 Возвращает b64bytes.decode()
```

<a id="sym-2113992"></a>

## do_program_ended_update

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 2909 · function

```
do_program_ended_update( self, *, program_name: str, returncode: int, get_stdout_str: Callable[[], str], get_stderr_str: Callable[[], str], )
```

AST · строки 2909–3060

```
2920 Вызывает self._update_widget_classes()
2924 Записывает в remaining_homonyms значение self.program_start_queue.running_puuids_named( program_name)
2926 Цикл — for prog_id in remaining_homonyms
2927   Если program_name != UnrealJobs.Retrieve.value
2928     Вызывает LOGGER.warning( f'{self.name}: But ({prog_id}) with the same name ' f'"{program_name}" is still in the list, which is unusual')
2932 Если program_name == UnrealJobs.Unreal.value and not len(remaining_homonyms)
2934   Если DeviceUnreal.csettings["retrieve_logs"].get_value()
2935     Записывает в log_success значение self.start_retrieve_log(unreal_exit_code=returncode)
2936     Записывает в utrace_success значение self.start_retrieve_utrace(unreal_exit_code=returncode)
2937     Если not log_success and not utrace_success
2938       Записывает в self.status значение DeviceStatus.CLOSED
2939   Иначе
2940     Записывает в self.status значение DeviceStatus.CLOSED
2942 Иначе, если program_name == UnrealJobs.Retrieve.value and not self.transfer_in_progress
2943   Записывает в self.status значение DeviceStatus.CLOSED
2945 Иначе, если program_name == UnrealJobs.Sync.value
2946   Если returncode == 0
2947     Вызывает LOGGER.info(f"{self.name}: Sync successful")
2948     Вызывает self.last_sync_filter_hash.update_value( self.inflight_sync_hash)
2951     Цикл — for device in self.devices_sharing_workspace()
2952       Вызывает device.device_qt_handler.signal_device_sync_update.emit( device, "Done")
2956       Если device.unreal_client.is_connected
2957         Вызывает device._request_roles_file()
2959   Иначе
2960     Вызывает LOGGER.error(f"{self.name}: Sync failed!")
2961     Цикл — for line in get_stdout_str().splitlines()
2962       Вызывает LOGGER.error(f"{self.name}: {line}")
2965     Записывает в self.inflight_engine_cl значение None
2966     Записывает в self.inflight_project_cl значение None
2969     Вызывает self.device_qt_handler.signal_device_sync_failed.emit(self)
2972   Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
2973     Вызывает self._request_version_files()
2974     Если self.inflight_engine_cl
2975       Записывает в self.engine_changelist значение self.inflight_engine_cl
2976       Записывает в self.inflight_engine_cl значение None
2979   Если self.inflight_project_cl
2980     Записывает в self.project_changelist значение self.inflight_project_cl
2981     Записывает в self.inflight_project_cl значение None
2983   Записывает в self.inflight_sync_hash значение None
2985   Записывает в self.status значение DeviceStatus.CLOSED
2987   Цикл — for other in self.devices_sharing_workspace(skip=self)
2988     Записывает в sync_method значение CONFIG.ENGINE_SYNC_METHOD.get_value()
2989     Если sync_method == EngineSyncMethod.Build_Engine.value
2990       Записывает в other.engine_changelist значение self.engine_changelist
2992     Записывает в other.project_changelist значение self.project_changelist
2993     Записывает в other.status значение DeviceStatus.CLOSED
2995 Иначе, если program_name.startswith(UnrealJobs.BuildPrefix.value)
2996   Если returncode == 0
2997     Вызывает LOGGER.info(f"{self.name}: {program_name} successful!")
2998   Иначе
2999     Вызывает LOGGER.error(f"{self.name}: {program_name} failed!")
3003     Записывает в error_pattern значение re.compile(r"error [A-Z]{1,3}[0-9]{4}")
3004     Цикл — for line in get_stdout_str().splitlines()
3005       Если error_pattern.search(line)
3006         Вызывает LOGGER.error(f"{self.name}: {line}")
3008   Записывает в remaining_build_names значение list(filter(lambda name: name.startswith(UnrealJobs.BuildPrefix.value), self.program_start_queue.rd_puuid_by_name.keys()))
3011   Если not remaining_build_names
3012     Цикл — for device in self.devices_sharing_workspace()
3013       Записывает в device.status значение DeviceStatus.CLOSED
3017     Вызывает self._request_syncstatus()
3018     Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
3019       Вызывает self._request_version_files()
3021 Иначе, если program_name == UnrealJobs.SyncStatus.value
3022   Записывает в output значение get_stdout_str()
3024   Защищённый блок — try
3025     Обновляет syncstatus операцией : dict = с json.loads(output)
3026     Обработчик исключения — except Exception
3027       Записывает в stderr значение ''
3028       Защищённый блок — try
3029         Записывает в stderr значение get_stderr_str()
3030         Обработчик исключения — except KeyError
3031           Операция — pass
3033       Вызывает LOGGER.error(f'{self.name}: Error parsing syncstatus output: {output}')
3035       Если stderr
3036         Вызывает LOGGER.error(f'{self.name}: stderr: {stderr}')
3038       Вызывает LOGGER.error(f'{self.name}: Could not retrieve sync status. ' 'Are the source control settings correctly configured?')
3041       Цикл — for device in self.devices_sharing_workspace()
3042         Если CONFIG.ENGINE_SYNC_METHOD.get_value() == EngineSyncMethod.Build_Engine.value
3043           Записывает в device.engine_changelist значение '(unknown)'
3044         Записывает в device.project_changelist значение '(unknown)'
3046       Завершает вызов без значения
3048   Цикл — for device in self.devices_sharing_workspace()
3049     Записывает в dirty_str значение '*' if syncstatus.get('dirty') else ''
3050     Если engine_cl := syncstatus.get('engine_cl')
3051       Записывает в device.engine_changelist значение f'{engine_cl}{dirty_str}'
3052     Если project_cl := syncstatus.get('project_cl')
3053       Записывает в device.project_changelist значение f'{project_cl}{dirty_str}'
3055 Иначе, если program_name == UnrealJobs.PackageGame.value
3056   Записывает в self.status значение DeviceStatus.CLOSED
3057   Записывает в percentstr значение '100%'
3058   Если returncode != 0
3059     Записывает в percentstr значение 'fail'
3060   Вызывает self.widget.update_package_status(device=self, step='', percentstr=percentstr)
```

<a id="sym-2113993"></a>

## on_program_killed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3062 · function

```
on_program_killed(self, message)
```

AST · строки 3062–3077

```
3063 Операция — '''
    Handler of killed program. Expect on_program_ended for anything other
    than a fail.
    '''
3067 Вызывает self._update_widget_classes()
3069 Если not message['bAck']
3071   Записывает в puuid значение uuid.UUID(message['puuid'])
3072   Вызывает self.program_start_queue.on_program_ended( puuid=puuid, unreal_client=self.unreal_client)
3075   Вызывает LOGGER.error( f"{self.name} Unable to close program with id {str(puuid)}. " f"Error was '{message['error']}''")
```

<a id="sym-2113994"></a>

## on_file_received

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3079 · function

```
on_file_received(self, source_path, content)
```

AST · строки 3079–3087

```
3080 Если source_path.endswith('.version') or source_path.endswith('.target')
3081   Вызывает self._on_receive_version_file(source_path, content)
3082   Завершает вызов без значения
3084 Записывает в roles_filename значение DeviceUnreal.csettings["roles_filename"].get_value(self.name)
3085 Если roles_filename and source_path.endswith(roles_filename)
3086   Вызывает self._on_receive_roles(content)
3087   Завершает вызов без значения
```

<a id="sym-2113995"></a>

## _on_receive_roles

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3089 · function

```
_on_receive_roles(self, content)
```

AST · строки 3089–3103

```
3090 Записывает в decoded_content значение base64.b64decode(content).decode()
3091 Записывает в tags значение parse_unreal_tag_file(decoded_content.splitlines())
3092 Вызывает self.setting_roles.update_possible_values(tags)
3093 Вызывает LOGGER.info(f"{self.name}: All possible roles: {tags}")
3094 Записывает в unsupported_roles значение [ role for role in self.setting_roles.get_value() if role not in tags]
3097 Если len(unsupported_roles) > 0
3098   Вызывает LOGGER.error( f"{self.name}: Found unsupported roles: " f"{unsupported_roles}")
3101   Вызывает LOGGER.error( f"{self.name}: Please change the roles for this device in " "the settings or in the unreal project settings!")
```

<a id="sym-2113996"></a>

## _on_receive_version_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3105 · function

```
_on_receive_version_file(self, source_path: str, content)
```

AST · строки 3105–3137

```
3106 Операция — '''
    Handles .version/.target files (see _request_version_files)
    '''
3109 Записывает в decoded_content значение base64.b64decode(content).decode()
3110 Записывает в data значение json.loads(decoded_content)
3112 Если source_path.endswith('.target')
3113   Записывает в data значение data.get('Version')
3115 Записывает в changelist значение data.get('Changelist')
3116 Записывает в compatible_cl значение data.get('CompatibleChangelist')
3118 Цикл — for device in self.devices_sharing_workspace()
3119   Если source_path.endswith('Build.version')
3120     Записывает в device._synced_changelist значение changelist
3121     Записывает в device._synced_compatible_cl значение compatible_cl
3124     Записывает в sb_buildver значение ugs_utils.get_sb_buildver()
3125     Записывает в local_branch значение sb_buildver.get('BranchName')
3126     Записывает в remote_branch значение data.get('BranchName')
3127     Если local_branch is None or local_branch != remote_branch
3128       Вызывает LOGGER.warn(f'{self.name}: Workspace BranchName differs! ({remote_branch})')
3130   Иначе, если source_path.endswith('UnrealEditor.version')
3131     Записывает в device._built_eng_changelist значение changelist
3132     Записывает в device._built_eng_compatible_cl значение compatible_cl
3133   Иначе, если source_path.endswith('.target')
3134     Записывает в device._built_proj_changelist значение changelist
3135     Записывает в device._built_proj_compatible_cl значение compatible_cl
3137 Вызывает self.device_qt_handler.signal_device_built_changelist_changed.emit(self)
```

<a id="sym-2113997"></a>

## on_file_receive_failed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3139 · function

```
on_file_receive_failed(self, source_path, error)
```

AST · строки 3139–3154

```
3140 Записывает в roles_filename значение DeviceUnreal.csettings["roles_filename"].get_value(self.name)
3141 Если roles_filename and source_path.endswith(roles_filename)
3146   Вызывает self.setting_roles.update_possible_values([])
3148   Записывает в roles значение self.setting_roles.get_value()
3149   Если len(roles) > 0
3150     Вызывает LOGGER.error( f"{self.name}: Error receiving role file from listener and " f"device claims to have these roles: {' | '.join(roles)}")
3154 Вызывает LOGGER.error(f"{self.name}: Error retrieving file {source_path}: {error}")
```

<a id="sym-2113998"></a>

## on_listener_programstdout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3156 · function

```
on_listener_programstdout(self, message)
```

AST · строки 3156–3234

```
3157 Операция — ''' Handles updates to stdout of programs
    Particularly useful to update build progress
    '''
3160 Записывает в process значение message['process']
3162 Если process['caller'] != self.name
3163   Завершает вызов без значения
3165 Записывает в stdoutbytes значение base64.b64decode(message['partialStdoutB64'])
3166 Записывает в stdout значение stdoutbytes.decode()
3167 Записывает в lines значение list(filter(None, stdout.splitlines()))
3169 Записывает в already_logged значение False
3181 Если process['name'].startswith(UnrealJobs.BuildPrefix.value)
3182   Цикл — for line in lines
3183     Если '@progress' not in line
3184       Переходит к следующей итерации — continue
3186     Записывает в stepparts значение line.split("'")
3188     Если len(stepparts) < 2
3189       Выходит из ближайшего цикла или switch — break
3191     Записывает в step значение stepparts[-2].strip()
3192     Записывает в percent значение line.split(' ')[-1].strip()
3194     Если percent[-1] != '%'
3195       Переходит к следующей итерации — continue
3197     Цикл — for device in self.devices_sharing_workspace()
3198       Вызывает device.device_qt_handler.signal_device_build_update.emit( device, step, percent)
3201 Иначе, если process['name'] == UnrealJobs.Sync.value
3202   Цикл — for line in lines
3203     Записывает в already_logged значение True
3205     Если 'ERROR' in line
3206       Записывает в log_fn значение LOGGER.error
3207     Иначе, если 'WARNING' in line
3208       Записывает в log_fn значение LOGGER.warning
3209     Иначе
3210       Записывает в log_fn значение LOGGER.debug
3212     Вызывает log_fn(f"{self.name} {process['name']}: {line}")
3214     Если 'Progress:' not in line
3215       Переходит к следующей итерации — continue
3217     Записывает в match значение re.search(r'Progress: (\d{1,3}\.\d\d%)', line)
3218     Если not match
3219       Переходит к следующей итерации — continue
3221     Записывает в sync_progress значение match.group(1)
3222     Цикл — for device in self.devices_sharing_workspace()
3223       Вызывает device.device_qt_handler.signal_device_sync_update.emit( device, sync_progress)
3226 Иначе, если process['name'] == UnrealJobs.PackageGame.value
3227   Записывает в step значение ''
3228   Записывает в sync_progress значение ''
3229   Вызывает self.device_qt_handler.signal_device_package_update.emit( self, step, sync_progress)
3232 Если not already_logged
3233   Цикл — for line in lines
3234     Вызывает LOGGER.debug(f"{self.name} {process['name']}: {line}")
```

<a id="sym-2113999"></a>

## devices

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3237 · function

```
Generator[DeviceUnreal,None,None] devices( cls, *, where: Callable[[DeviceUnreal], bool] = lambda _: True, only_connected: bool = True, skip: Optional[DeviceUnreal] = None, )
```

AST · строки 3237–3251

```
3243 Цикл — for other in cls.active_unreal_devices
3244   Если other == skip
3245     Переходит к следующей итерации — continue
3247   Если only_connected and other.is_disconnected
3248     Переходит к следующей итерации — continue
3250   Если where(other)
3251     Передаёт управление итератору — yield other
```

<a id="sym-2114000"></a>

## devices_sharing_workspace

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/devices/unreal/plugin_unreal.py, строка 3253 · function

```
Generator[DeviceUnreal,None,None] devices_sharing_workspace( self, *, only_connected: bool = True, skip: Optional[DeviceUnreal] = None, )
```

AST · строки 3253–3280

```
3259 Вложенное определение — def get_ws(device):
3262 Вложенное определение — def get_prj_ws(device):
3265 Записывает в self_ws значение get_ws(self)
3266 Записывает в self_prj_ws значение get_prj_ws(self)
3268 Вложенное определение — def predicate(device: DeviceUnreal):
3276 Возвращает DeviceUnreal.devices( where=predicate, only_connected=only_connected, skip=skip, )
```

