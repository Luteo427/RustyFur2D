# Записи 762001–763000

[По модулям](README.md) · [Предыдущий том](symbols-0762.md) · [Следующий том](symbols-0764.md)

<a id="sym-762001"></a>

## pxr_CLI::CLI::App::remove_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7550 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::remove_needs(App * app)
```

AST · строки 7550–7557

```
7551 Объявляет — auto iterator = std::find(std::begin(need_subcommands_), std::end(need_subcommands_), app);
7552 Если (iterator == std::end(need_subcommands_))
7553   Возвращает false
7555 Вызывает need_subcommands_.erase(iterator)
7556 Возвращает true
```

<a id="sym-762002"></a>

## pxr_CLI::CLI::App::help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7559 · function

```
CLI11_NODISCARD CLI11_INLINE std::string pxr_CLI::CLI::App::help(std::string prev,AppFormatMode mode) const
```

Границы Ctags · строки 7559–7571

```
7560 Если (prev.empty())
7561   Записывает в prev значение get_name()
7562 Иначе
7563   Обновляет prev операцией += с " " + get_name()
7566 Объявляет — auto selected_subcommands = get_subcommands();
7567 Если (!selected_subcommands.empty())
7568   Возвращает selected_subcommands.at(0)->help(prev, mode)
7570 Возвращает formatter_->make_help(this, prev, mode)
```

<a id="sym-762003"></a>

## pxr_CLI::CLI::App::version

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7573 · function

```
CLI11_NODISCARD CLI11_INLINE std::string pxr_CLI::CLI::App::version() const
```

Границы Ctags · строки 7573–7588

```
7574 Объявляет — std::string val;
7575 Если (version_ptr_ != nullptr)
7576   Объявляет — auto rv = version_ptr_->results();
7577   Вызывает version_ptr_->clear()
7578   Вызывает version_ptr_->add_result("true")
7579   Защищённый блок — try
7580     Вызывает version_ptr_->run_callback()
7581     Обработчик исключения — catch(const CLI::CallForVersion &cfv)
7582       Записывает в val значение cfv.what()
7584   Вызывает version_ptr_->clear()
7585   Вызывает version_ptr_->add_result(rv)
7587 Возвращает val
```

<a id="sym-762004"></a>

## pxr_CLI::CLI::App::get_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7590 · function

```
CLI11_INLINE std::vector<const Option * > pxr_CLI::CLI::App::get_options(const std::function<bool (const Option *)> filter) const
```

Границы Ctags · строки 7590–7603

```
7591 Объявляет — std::vector<const Option *> options(options_.size());
7592 Вызывает std::transform( std::begin(options_), std::end(options_), std::begin(options), [](const Option_p &val) { return val.get(); })
7595 Если (filter)
7596   Вызывает options.erase(std::remove_if(std::begin(options), std::end(options), [&filter](const Option *opt) { return !filter(opt); }), std::end(options))
7602 Возвращает options
```

<a id="sym-762005"></a>

## pxr_CLI::CLI::App::get_options::__anon06fa16e44702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7593 · function

```
pxr_CLI::CLI::App::get_options::__anon06fa16e44702(const Option_p &val)
```

Лямбда AST · строки 7593–7593

```
7593 Захват лямбды — []
7593 Возвращает val.get()
```

<a id="sym-762006"></a>

## pxr_CLI::CLI::App::get_options::__anon06fa16e44802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7598 · function

```
pxr_CLI::CLI::App::get_options::__anon06fa16e44802(const Option *opt)
```

Лямбда AST · строки 7598–7598

```
7598 Захват лямбды — [&filter]
7598 Возвращает !filter(opt)
```

<a id="sym-762007"></a>

## pxr_CLI::CLI::App::get_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7605 · function

```
CLI11_INLINE std::vector<Option * > pxr_CLI::CLI::App::get_options(const std::function<bool (Option *)> filter)
```

Границы Ctags · строки 7605–7617

```
7606 Объявляет — std::vector<Option *> options(options_.size());
7607 Вызывает std::transform( std::begin(options_), std::end(options_), std::begin(options), [](const Option_p &val) { return val.get(); })
7610 Если (filter)
7611   Вызывает options.erase( std::remove_if(std::begin(options), std::end(options), [&filter](Option *opt) { return !filter(opt); }), std::end(options))
7616 Возвращает options
```

<a id="sym-762008"></a>

## pxr_CLI::CLI::App::get_options::__anon06fa16e44902

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7608 · function

```
pxr_CLI::CLI::App::get_options::__anon06fa16e44902(const Option_p &val)
```

Лямбда AST · строки 7608–7608

```
7608 Захват лямбды — []
7608 Возвращает val.get()
```

<a id="sym-762009"></a>

## pxr_CLI::CLI::App::get_options::__anon06fa16e44a02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7612 · function

```
pxr_CLI::CLI::App::get_options::__anon06fa16e44a02(Option *opt)
```

Лямбда AST · строки 7612–7612

```
7612 Захват лямбды — [&filter]
7612 Возвращает !filter(opt)
```

<a id="sym-762010"></a>

## pxr_CLI::CLI::App::get_option_no_throw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7619 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::get_option_no_throw(std::string option_name)
```

AST · строки 7619–7635

```
7620 Перебор — for(Option_p &opt : options_)
7621   Если (opt->check_name(option_name))
7622     Возвращает opt.get()
7625 Перебор — for(auto &subc : subcommands_)
7627   Если (subc->get_name().empty())
7628     Объявляет — auto *opt = subc->get_option_no_throw(option_name);
7629     Если (opt != nullptr)
7630       Возвращает opt
7634 Возвращает nullptr
```

<a id="sym-762011"></a>

## pxr_CLI::CLI::App::get_option_no_throw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7637 · function

```
CLI11_NODISCARD CLI11_INLINE const Option * pxr_CLI::CLI::App::get_option_no_throw(std::string option_name) const
```

AST · строки 7637–7653

```
7638 Перебор — for(const Option_p &opt : options_)
7639   Если (opt->check_name(option_name))
7640     Возвращает opt.get()
7643 Перебор — for(const auto &subc : subcommands_)
7645   Если (subc->get_name().empty())
7646     Объявляет — auto *opt = subc->get_option_no_throw(option_name);
7647     Если (opt != nullptr)
7648       Возвращает opt
7652 Возвращает nullptr
```

<a id="sym-762012"></a>

## pxr_CLI::CLI::App::get_display_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7655 · function

```
CLI11_NODISCARD CLI11_INLINE std::string pxr_CLI::CLI::App::get_display_name(bool with_aliases) const
```

Границы Ctags · строки 7655–7669

```
7656 Если (name_.empty())
7657   Возвращает std::string("[Option Group: ") + get_group() + "]"
7659 Если (aliases_.empty() || !with_aliases)
7660   Возвращает name_
7662 Объявляет — std::string dispname = name_;
7663 Перебор — for(const auto &lalias : aliases_)
7664   Вызывает dispname.push_back(',')
7665   Вызывает dispname.push_back(' ')
7666   Вызывает dispname.append(lalias)
7668 Возвращает dispname
```

<a id="sym-762013"></a>

## pxr_CLI::CLI::App::check_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7671 · function

```
CLI11_NODISCARD CLI11_INLINE bool pxr_CLI::CLI::App::check_name(std::string name_to_check) const
```

AST · строки 7671–7697

```
7672 Объявляет — std::string local_name = name_;
7673 Если (ignore_underscore_)
7674   Записывает в local_name значение detail::remove_underscore(name_)
7675   Записывает в name_to_check значение detail::remove_underscore(name_to_check)
7677 Если (ignore_case_)
7678   Записывает в local_name значение detail::to_lower(name_)
7679   Записывает в name_to_check значение detail::to_lower(name_to_check)
7682 Если (local_name == name_to_check)
7683   Возвращает true
7685 Перебор — for(auto les : aliases_)
7686   Если (ignore_underscore_)
7687     Записывает в les значение detail::remove_underscore(les)
7689   Если (ignore_case_)
7690     Записывает в les значение detail::to_lower(les)
7692   Если (les == name_to_check)
7693     Возвращает true
7696 Возвращает false
```

<a id="sym-762014"></a>

## pxr_CLI::CLI::App::get_groups

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7699 · function

```
CLI11_NODISCARD CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::App::get_groups() const
```

Границы Ctags · строки 7699–7710

```
7700 Объявляет — std::vector<std::string> groups;
7702 Перебор — for(const Option_p &opt : options_)
7704   Если (std::find(groups.begin(), groups.end(), opt->get_group()) == groups.end())
7705     Вызывает groups.push_back(opt->get_group())
7709 Возвращает groups
```

<a id="sym-762015"></a>

## pxr_CLI::CLI::App::remaining

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7712 · function

```
CLI11_NODISCARD CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::App::remaining(bool recurse) const
```

Границы Ctags · строки 7712–7736

```
7713 Объявляет — std::vector<std::string> miss_list;
7714 Перебор — for(const std::pair<detail::Classifier, std::string> &miss : missing_)
7715   Вызывает miss_list.push_back(std::get<1>(miss))
7718 Если (recurse)
7719   Если (!allow_extras_)
7720     Перебор — for(const auto &sub : subcommands_)
7721       Если (sub->name_.empty() && !sub->missing_.empty())
7722         Перебор — for(const std::pair<detail::Classifier, std::string> &miss : sub->missing_)
7723           Вызывает miss_list.push_back(std::get<1>(miss))
7730   Перебор — for(const App *sub : parsed_subcommands_)
7731     Объявляет — std::vector<std::string> output = sub->remaining(recurse);
7732     Вызывает std::copy(std::begin(output), std::end(output), std::back_inserter(miss_list))
7735 Возвращает miss_list
```

<a id="sym-762016"></a>

## pxr_CLI::CLI::App::remaining_for_passthrough

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7738 · function

```
CLI11_NODISCARD CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::App::remaining_for_passthrough(bool recurse) const
```

Границы Ctags · строки 7738–7742

```
7739 Объявляет — std::vector<std::string> miss_list = remaining(recurse);
7740 Вызывает std::reverse(std::begin(miss_list), std::end(miss_list))
7741 Возвращает miss_list
```

<a id="sym-762017"></a>

## pxr_CLI::CLI::App::remaining_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7744 · function

```
CLI11_NODISCARD CLI11_INLINE std::size_t pxr_CLI::CLI::App::remaining_size(bool recurse) const
```

Границы Ctags · строки 7744–7756

```
7745 Объявляет — auto remaining_options = static_cast<std::size_t>(std::count_if( std::begin(missing_), std::end(missing_), [](const std::pair<detail::Classifier, std::string> &val) { return val.first != detail::Classifier::POSITIONAL_MARK; }));
7750 Если (recurse)
7751   Перебор — for(const App_p &sub : subcommands_)
7752     Обновляет remaining_options операцией += с sub->remaining_size(recurse)
7755 Возвращает remaining_options
```

<a id="sym-762018"></a>

## pxr_CLI::CLI::App::remaining_size::__anon06fa16e44b02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7746 · function

```
pxr_CLI::CLI::App::remaining_size::__anon06fa16e44b02(const std::pair<detail::Classifier, std::string> &val)
```

Лямбда AST · строки 7746–7748

```
7746 Захват лямбды — []
7747 Возвращает val.first != detail::Classifier::POSITIONAL_MARK
```

<a id="sym-762019"></a>

## pxr_CLI::CLI::App::_validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7758 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_validate() const
```

AST · строки 7758–7791

```
7760 Объявляет — auto pcount = std::count_if(std::begin(options_), std::end(options_), [](const Option_p &opt) { return opt->get_items_expected_max() >= detail::expected_max_vector_size && !opt->nonpositional(); });
7763 Если (pcount > 1)
7764   Объявляет — auto pcount_req = std::count_if(std::begin(options_), std::end(options_), [](const Option_p &opt) { return opt->get_items_expected_max() >= detail::expected_max_vector_size && !opt->nonpositional() && opt->get_required(); });
7768   Если (pcount - pcount_req > 1)
7769     Выбрасывает исключение — throw InvalidError(name_);
7773 Объявляет — std::size_t nameless_subs{0};
7774 Перебор — for(const App_p &app : subcommands_)
7775   Вызывает app->_validate()
7776   Если (app->get_name().empty())
7777     Операция — ++nameless_subs
7780 Если (require_option_min_ > 0)
7781   Если (require_option_max_ > 0)
7782     Если (require_option_max_ < require_option_min_)
7783       Выбрасывает исключение — throw(InvalidError("Required min options greater than required max options", ExitCodes::InvalidError));
7786   Если (require_option_min_ > (options_.size() + nameless_subs))
7787     Выбрасывает исключение — throw( InvalidError("Required min options greater than number of available options", ExitCodes::InvalidError));
```

<a id="sym-762020"></a>

## pxr_CLI::CLI::App::_validate::__anon06fa16e44c02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7760 · function

```
pxr_CLI::CLI::App::_validate::__anon06fa16e44c02(const Option_p &opt)
```

Лямбда AST · строки 7760–7762

```
7760 Захват лямбды — []
7761 Возвращает opt->get_items_expected_max() >= detail::expected_max_vector_size && !opt->nonpositional()
```

<a id="sym-762021"></a>

## pxr_CLI::CLI::App::_validate::__anon06fa16e44d02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7764 · function

```
pxr_CLI::CLI::App::_validate::__anon06fa16e44d02(const Option_p &opt)
```

Лямбда AST · строки 7764–7767

```
7764 Захват лямбды — []
7765 Возвращает opt->get_items_expected_max() >= detail::expected_max_vector_size && !opt->nonpositional() && opt->get_required()
```

<a id="sym-762022"></a>

## pxr_CLI::CLI::App::_configure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7793 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_configure()
```

AST · строки 7793–7811

```
7794 Если (default_startup == startup_mode::enabled)
7795   Записывает в disabled_ значение false
7796 Иначе
7796   Если (default_startup == startup_mode::disabled)
7797     Записывает в disabled_ значение true
7799 Перебор — for(const App_p &app : subcommands_)
7800   Если (app->has_automatic_name_)
7801     Вызывает app->name_.clear()
7803   Если (app->name_.empty())
7804     Записывает в app->fallthrough_ значение false
7805     Записывает в app->prefix_command_ значение false
7808   Записывает в app->parent_ значение this
7809   Вызывает app->_configure()
```

<a id="sym-762023"></a>

## pxr_CLI::CLI::App::run_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7813 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::run_callback(bool final_mode,bool suppress_final_callback)
```

AST · строки 7813–7838

```
7814 Вызывает pre_callback()
7816 Если (!final_mode && parse_complete_callback_)
7817   Вызывает parse_complete_callback_()
7820 Перебор — for(App *subc : get_subcommands())
7821   Если (subc->parent_ == this)
7822     Вызывает subc->run_callback(true, suppress_final_callback)
7826 Перебор — for(auto &subc : subcommands_)
7827   Если (subc->name_.empty() && subc->count_all() > 0)
7828     Вызывает subc->run_callback(true, suppress_final_callback)
7833 Если (final_callback_ && (parsed_ > 0) && (!suppress_final_callback))
7834   Если (!name_.empty() || count_all() > 0 || parent_ == nullptr)
7835     Вызывает final_callback_()
```

<a id="sym-762024"></a>

## pxr_CLI::CLI::App::_valid_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7840 · function

```
CLI11_NODISCARD CLI11_INLINE bool pxr_CLI::CLI::App::_valid_subcommand(const std::string & current,bool ignore_used) const
```

AST · строки 7840–7851

```
7842 Если (require_subcommand_max_ != 0 && parsed_subcommands_.size() >= require_subcommand_max_)
7843   Возвращает parent_ != nullptr && parent_->_valid_subcommand(current, ignore_used)
7845 Объявляет — auto *com = _find_subcommand(current, true, ignore_used);
7846 Если (com != nullptr)
7847   Возвращает true
7850 Возвращает parent_ != nullptr && parent_->_valid_subcommand(current, ignore_used)
```

<a id="sym-762025"></a>

## pxr_CLI::CLI::App::_recognize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7853 · function

```
CLI11_NODISCARD CLI11_INLINE detail::Classifier pxr_CLI::CLI::App::_recognize(const std::string & current,bool ignore_used_subcommands) const
```

Границы Ctags · строки 7853–7876

```
7855 Объявляет — std::string dummy1, dummy2;
7857 Если (current == "--")
7858   Возвращает detail::Classifier::POSITIONAL_MARK
7859 Если (_valid_subcommand(current, ignore_used_subcommands))
7860   Возвращает detail::Classifier::SUBCOMMAND
7861 Если (detail::split_long(current, dummy1, dummy2))
7862   Возвращает detail::Classifier::LONG
7863 Если (detail::split_short(current, dummy1, dummy2))
7864   Если (dummy1[0] >= '0' && dummy1[0] <= '9')
7865     Если (get_option_no_throw(std::string{'-', dummy1[0]}) == nullptr)
7866       Возвращает detail::Classifier::NONE
7869   Возвращает detail::Classifier::SHORT
7871 Если ((allow_windows_style_options_) && (detail::split_windows_style(current, dummy1, dummy2)))
7872   Возвращает detail::Classifier::WINDOWS_STYLE
7873 Если ((current == "++") && !name_.empty() && parent_ != nullptr)
7874   Возвращает detail::Classifier::SUBCOMMAND_TERMINATOR
7875 Возвращает detail::Classifier::NONE
```

<a id="sym-762026"></a>

## pxr_CLI::CLI::App::_process_config_file

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7878 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_config_file()
```

AST · строки 7878–7908

```
7879 Если (config_ptr_ != nullptr)
7880   Объявляет — bool config_required = config_ptr_->get_required();
7881   Объявляет — auto file_given = config_ptr_->count() > 0;
7882   Объявляет — auto config_files = config_ptr_->as<std::vector<std::string>>();
7883   Если (config_files.empty() || config_files.front().empty())
7884     Если (config_required)
7885       Выбрасывает исключение — throw FileError::Missing("no specified config file");
7887     Завершает вызов без значения
7889   Цикл — for(auto rit = config_files.rbegin(); rit != config_files.rend(); ++rit)
7890     Объявляет — const auto &config_file = *rit;
7891     Объявляет — auto path_result = detail::check_path(config_file.c_str());
7892     Если (path_result == detail::path_type::file)
7893       Защищённый блок — try
7894         Объявляет — std::vector<ConfigItem> values = config_formatter_->from_file(config_file);
7895         Вызывает _parse_config(values)
7896         Если (!file_given)
7897           Вызывает config_ptr_->add_result(config_file)
7899         Обработчик исключения — catch(const FileError &)
7900           Если (config_required || file_given)
7901             Выбрасывает исключение — throw;
7903     Иначе
7903       Если (config_required || file_given)
7904         Выбрасывает исключение — throw FileError::Missing(config_file);
```

<a id="sym-762027"></a>

## pxr_CLI::CLI::App::_process_env

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7910 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_env()
```

AST · строки 7910–7940

```
7911 Перебор — for(const Option_p &opt : options_)
7912   Если (opt->count() == 0 && !opt->envname_.empty())
7913     Объявляет — char *buffer = nullptr;
7914     Объявляет — std::string ename_string;
7916     Ветка препроцессора — #ifdef _MSC_VER
7918       Объявляет — std::size_t sz = 0;
7919       Если (_dupenv_s(&buffer, &sz, opt->envname_.c_str()) == 0 && buffer != nullptr)
7920         Записывает в ename_string значение std::string(buffer)
7921         Вызывает free(buffer)
7923       Ветка препроцессора — #else
7925         Записывает в buffer значение std::getenv(opt->envname_.c_str())
7926         Если (buffer != nullptr)
7927           Записывает в ename_string значение std::string(buffer)
7930     Если (!ename_string.empty())
7931       Вызывает opt->add_result(ename_string)
7936 Перебор — for(App_p &sub : subcommands_)
7937   Если (sub->get_name().empty() || !sub->parse_complete_callback_)
7938     Вызывает sub->_process_env()
```

<a id="sym-762028"></a>

## pxr_CLI::CLI::App::_process_callbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7942 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_callbacks()
```

AST · строки 7942–7964

```
7944 Перебор — for(App_p &sub : subcommands_)
7946   Если (sub->get_name().empty() && sub->parse_complete_callback_)
7947     Если (sub->count_all() > 0)
7948       Вызывает sub->_process_callbacks()
7949       Вызывает sub->run_callback()
7954 Перебор — for(const Option_p &opt : options_)
7955   Если ((*opt) && !opt->get_callback_run())
7956     Вызывает opt->run_callback()
7959 Перебор — for(App_p &sub : subcommands_)
7960   Если (!sub->parse_complete_callback_)
7961     Вызывает sub->_process_callbacks()
```

<a id="sym-762029"></a>

## pxr_CLI::CLI::App::_process_help_flags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7966 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_help_flags(bool trigger_help,bool trigger_all_help) const
```

AST · строки 7966–7986

```
7967 Объявляет — const Option *help_ptr = get_help_ptr();
7968 Объявляет — const Option *help_all_ptr = get_help_all_ptr();
7970 Если (help_ptr != nullptr && help_ptr->count() > 0)
7971   Записывает в trigger_help значение true
7972 Если (help_all_ptr != nullptr && help_all_ptr->count() > 0)
7973   Записывает в trigger_all_help значение true
7976 Если (!parsed_subcommands_.empty())
7977   Перебор — for(const App *sub : parsed_subcommands_)
7978     Вызывает sub->_process_help_flags(trigger_help, trigger_all_help)
7981 Иначе
7981   Если (trigger_all_help)
7982     Выбрасывает исключение — throw CallForAllHelp();
7983   Иначе
7983     Если (trigger_help)
7984       Выбрасывает исключение — throw CallForHelp();
```

<a id="sym-762030"></a>

## pxr_CLI::CLI::App::_process_requirements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7988 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_requirements()
```

AST · строки 7988–8114

```
7990 Объявляет — bool excluded{false};
7991 Объявляет — std::string excluder;
7992 Перебор — for(const auto &opt : exclude_options_)
7993   Если (opt->count() > 0)
7994     Записывает в excluded значение true
7995     Записывает в excluder значение opt->get_name()
7998 Перебор — for(const auto &subc : exclude_subcommands_)
7999   Если (subc->count_all() > 0)
8000     Записывает в excluded значение true
8001     Записывает в excluder значение subc->get_display_name()
8004 Если (excluded)
8005   Если (count_all() > 0)
8006     Выбрасывает исключение — throw ExcludesError(get_display_name(), excluder);
8009   Завершает вызов без значения
8013 Объявляет — bool missing_needed{false};
8014 Объявляет — std::string missing_need;
8015 Перебор — for(const auto &opt : need_options_)
8016   Если (opt->count() == 0)
8017     Записывает в missing_needed значение true
8018     Записывает в missing_need значение opt->get_name()
8021 Перебор — for(const auto &subc : need_subcommands_)
8022   Если (subc->count_all() == 0)
8023     Записывает в missing_needed значение true
8024     Записывает в missing_need значение subc->get_display_name()
8027 Если (missing_needed)
8028   Если (count_all() > 0)
8029     Выбрасывает исключение — throw RequiresError(get_display_name(), missing_need);
8032   Завершает вызов без значения
8035 Объявляет — std::size_t used_options = 0;
8036 Перебор — for(const Option_p &opt : options_)
8038   Если (opt->count() != 0)
8039     Операция — ++used_options
8042   Если (opt->get_required() && opt->count() == 0)
8043     Выбрасывает исключение — throw RequiredError(opt->get_name());
8046   Перебор — for(const Option *opt_req : opt->needs_)
8047     Если (opt->count() > 0 && opt_req->count() == 0)
8048       Выбрасывает исключение — throw RequiresError(opt->get_name(), opt_req->get_name());
8050   Перебор — for(const Option *opt_ex : opt->excludes_)
8051     Если (opt->count() > 0 && opt_ex->count() != 0)
8052       Выбрасывает исключение — throw ExcludesError(opt->get_name(), opt_ex->get_name());
8055 Если (require_subcommand_min_ > 0)
8056   Объявляет — auto selected_subcommands = get_subcommands();
8057   Если (require_subcommand_min_ > selected_subcommands.size())
8058     Выбрасывает исключение — throw RequiredError::Subcommand(require_subcommand_min_);
8065 Перебор — for(App_p &sub : subcommands_)
8066   Если (sub->disabled_)
8067     Переходит к следующей итерации — continue;
8068   Если (sub->name_.empty() && sub->count_all() > 0)
8069     Операция — ++used_options
8073 Если (require_option_min_ > used_options || (require_option_max_ > 0 && require_option_max_ < used_options))
8074   Объявляет — auto option_list = detail::join(options_, [this](const Option_p &ptr) { if(ptr.get() == help_ptr_ || ptr.get() == help_all_ptr_) { return std::string{}; } return ptr->get_name(false, true); });
8081   Объявляет — auto subc_list = get_subcommands([](App *app) { return ((app->get_name().empty()) && (!app->disabled_)); });
8082   Если (!subc_list.empty())
8083     Обновляет option_list операцией += с "," + detail::join(subc_list, [](const App *app) { return app->get_display_name(); })
8085   Выбрасывает исключение — throw RequiredError::Option(require_option_min_, require_option_max_, used_options, option_list);
8089 Перебор — for(App_p &sub : subcommands_)
8090   Если (sub->disabled_)
8091     Переходит к следующей итерации — continue;
8092   Если (sub->name_.empty() && sub->required_ == false)
8093     Если (sub->count_all() == 0)
8094       Если (require_option_min_ > 0 && require_option_min_ <= used_options)
8095         Переходит к следующей итерации — continue;
8099       Если (require_option_max_ > 0 && used_options >= require_option_min_)
8100         Переходит к следующей итерации — continue;
8106   Если (sub->count() > 0 || sub->name_.empty())
8107     Вызывает sub->_process_requirements()
8110   Если (sub->required_ && sub->count_all() == 0)
8111     Выбрасывает исключение — throw(CLI::RequiredError(sub->get_display_name()));
```

<a id="sym-762031"></a>

## pxr_CLI::CLI::App::_process_requirements::__anon06fa16e44e02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8074 · function

```
pxr_CLI::CLI::App::_process_requirements::__anon06fa16e44e02(const Option_p &ptr)
```

Лямбда AST · строки 8074–8079

```
8074 Захват лямбды — [this]
8075 Если (ptr.get() == help_ptr_ || ptr.get() == help_all_ptr_)
8076   Возвращает std::string{}
8078 Возвращает ptr->get_name(false, true)
```

<a id="sym-762032"></a>

## pxr_CLI::CLI::App::_process_requirements::__anon06fa16e44f02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8081 · function

```
pxr_CLI::CLI::App::_process_requirements::__anon06fa16e44f02(App *app)
```

Лямбда AST · строки 8081–8081

```
8081 Захват лямбды — []
8081 Возвращает ((app->get_name().empty()) && (!app->disabled_))
```

<a id="sym-762033"></a>

## pxr_CLI::CLI::App::_process_requirements::__anon06fa16e45002

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8083 · function

```
pxr_CLI::CLI::App::_process_requirements::__anon06fa16e45002(const App *app)
```

Лямбда AST · строки 8083–8083

```
8083 Захват лямбды — []
8083 Возвращает app->get_display_name()
```

<a id="sym-762034"></a>

## pxr_CLI::CLI::App::_process

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8116 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process()
```

AST · строки 8116–8136

```
8117 Защищённый блок — try
8120   Вызывает _process_config_file()
8123   Вызывает _process_env()
8124   Обработчик исключения — catch(const CLI::FileError &)
8127     Вызывает _process_callbacks()
8128     Вызывает _process_help_flags()
8129     Выбрасывает исключение — throw;
8132 Вызывает _process_callbacks()
8133 Вызывает _process_help_flags()
8135 Вызывает _process_requirements()
```

<a id="sym-762035"></a>

## pxr_CLI::CLI::App::_process_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8138 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_extras()
```

AST · строки 8138–8150

```
8139 Если (!(allow_extras_ || prefix_command_))
8140   Объявляет — std::size_t num_left_over = remaining_size();
8141   Если (num_left_over > 0)
8142     Выбрасывает исключение — throw ExtrasError(name_, remaining(false));
8146 Перебор — for(App_p &sub : subcommands_)
8147   Если (sub->count() > 0)
8148     Вызывает sub->_process_extras()
```

<a id="sym-762036"></a>

## pxr_CLI::CLI::App::_process_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8152 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_process_extras(std::vector<std::string> & args)
```

AST · строки 8152–8165

```
8153 Если (!(allow_extras_ || prefix_command_))
8154   Объявляет — std::size_t num_left_over = remaining_size();
8155   Если (num_left_over > 0)
8156     Записывает в args значение remaining(false)
8157     Выбрасывает исключение — throw ExtrasError(name_, args);
8161 Перебор — for(App_p &sub : subcommands_)
8162   Если (sub->count() > 0)
8163     Вызывает sub->_process_extras(args)
```

<a id="sym-762037"></a>

## pxr_CLI::CLI::App::increment_parsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8167 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::increment_parsed()
```

AST · строки 8167–8173

```
8168 Операция — ++parsed_
8169 Перебор — for(App_p &sub : subcommands_)
8170   Если (sub->get_name().empty())
8171     Вызывает sub->increment_parsed()
```

<a id="sym-762038"></a>

## pxr_CLI::CLI::App::_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8175 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_parse(std::vector<std::string> & args)
```

AST · строки 8175–8201

```
8176 Вызывает increment_parsed()
8177 Вызывает _trigger_pre_parse(args.size())
8178 Объявляет — bool positional_only = false;
8180 Цикл с условием — while(!args.empty())
8181   Если (!_parse_single(args, positional_only))
8182     Выходит из ближайшего цикла или switch — break;
8186 Если (parent_ == nullptr)
8187   Вызывает _process()
8190   Вызывает _process_extras(args)
8193   Записывает в args значение remaining_for_passthrough(false)
8194 Иначе
8194   Если (parse_complete_callback_)
8195     Вызывает _process_env()
8196     Вызывает _process_callbacks()
8197     Вызывает _process_help_flags()
8198     Вызывает _process_requirements()
8199     Вызывает run_callback(false, true)
```

<a id="sym-762039"></a>

## pxr_CLI::CLI::App::_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8203 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_parse(std::vector<std::string> && args)
```

AST · строки 8203–8217

```
8206 Вызывает increment_parsed()
8207 Вызывает _trigger_pre_parse(args.size())
8208 Объявляет — bool positional_only = false;
8210 Цикл с условием — while(!args.empty())
8211   Вызывает _parse_single(args, positional_only)
8213 Вызывает _process()
8216 Вызывает _process_extras()
```

<a id="sym-762040"></a>

## pxr_CLI::CLI::App::_parse_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8219 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_parse_stream(std::istream & input)
```

AST · строки 8219–8228

```
8220 Объявляет — auto values = config_formatter_->from_config(input);
8221 Вызывает _parse_config(values)
8222 Вызывает increment_parsed()
8223 Вызывает _trigger_pre_parse(values.size())
8224 Вызывает _process()
8227 Вызывает _process_extras()
```

<a id="sym-762041"></a>

## pxr_CLI::CLI::App::_parse_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8230 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_parse_config(const std::vector<ConfigItem> & args)
```

AST · строки 8230–8235

```
8231 Перебор — for(const ConfigItem &item : args)
8232   Если (!_parse_single_config(item) && allow_config_extras_ == config_extras_mode::error)
8233     Выбрасывает исключение — throw ConfigError::Extras(item.fullname());
```

<a id="sym-762042"></a>

## pxr_CLI::CLI::App::_parse_single_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8237 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::_parse_single_config(const ConfigItem & item,std::size_t level)
```

AST · строки 8237–8315

```
8238 Если (level < item.parents.size())
8239   Защищённый блок — try
8240     Объявляет — auto *subcom = get_subcommand(item.parents.at(level));
8241     Объявляет — auto result = subcom->_parse_single_config(item, level + 1);
8243     Возвращает result
8244     Обработчик исключения — catch(const OptionNotFound &)
8245       Возвращает false
8249 Если (item.name == "++")
8250   Если (configurable_)
8251     Вызывает increment_parsed()
8252     Вызывает _trigger_pre_parse(2)
8253     Если (parent_ != nullptr)
8254       Вызывает parent_->parsed_subcommands_.push_back(this)
8257   Возвращает true
8260 Если (item.name == "--")
8261   Если (configurable_ && parse_complete_callback_)
8262     Вызывает _process_callbacks()
8263     Вызывает _process_requirements()
8264     Вызывает run_callback()
8266   Возвращает true
8268 Объявляет — Option *op = get_option_no_throw("--" + item.name);
8269 Если (op == nullptr)
8270   Если (item.name.size() == 1)
8271     Записывает в op значение get_option_no_throw("-" + item.name)
8274 Если (op == nullptr)
8275   Записывает в op значение get_option_no_throw(item.name)
8277 Если (op == nullptr)
8279   Если (get_allow_config_extras() == config_extras_mode::capture)
8281     Вызывает missing_.emplace_back(detail::Classifier::NONE, item.fullname())
8282   Возвращает false
8285 Если (!op->get_configurable())
8286   Если (get_allow_config_extras() == config_extras_mode::ignore_all)
8287     Возвращает false
8289   Выбрасывает исключение — throw ConfigError::NotConfigurable(item.fullname());
8292 Если (op->empty())
8294   Если (op->get_expected_min() == 0)
8295     Если (item.inputs.size() <= 1)
8297       Объявляет — auto res = config_formatter_->to_flag(item);
8298       Записывает в res значение op->get_flag_value(item.name, res)
8300       Вызывает op->add_result(res)
8301       Возвращает true
8303     Если (static_cast<int>(item.inputs.size()) > op->get_items_expected_max())
8304       Если (op->get_items_expected_max() > 1)
8305         Выбрасывает исключение — throw ArgumentMismatch::AtMost(item.fullname(), op->get_items_expected_max(), item.inputs.size());
8307       Выбрасывает исключение — throw ConversionError::TooManyInputsFlag(item.fullname());
8310   Вызывает op->add_result(item.inputs)
8311   Вызывает op->run_callback()
8314 Возвращает true
```

<a id="sym-762043"></a>

## pxr_CLI::CLI::App::_parse_single

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8317 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::_parse_single(std::vector<std::string> & args,bool & positional_only)
```

AST · строки 8317–8357

```
8318 Объявляет — bool retval = true;
8319 Объявляет — detail::Classifier classifier = positional_only ? detail::Classifier::NONE : _recognize(args.back());
8320 Выбор ветви — switch(classifier)
8321   Ветка detail::Classifier::POSITIONAL_MARK
8322     Вызывает args.pop_back()
8323     Записывает в positional_only значение true
8324     Если ((!_has_remaining_positionals()) && (parent_ != nullptr))
8325       Записывает в retval значение false
8326     Иначе
8327       Вызывает _move_to_missing(classifier, "--")
8329     Выходит из ближайшего цикла или switch — break;
8330   Ветка detail::Classifier::SUBCOMMAND_TERMINATOR
8332     Вызывает args.pop_back()
8333     Записывает в retval значение false
8334     Выходит из ближайшего цикла или switch — break;
8335   Ветка detail::Classifier::SUBCOMMAND
8336     Записывает в retval значение _parse_subcommand(args)
8337     Выходит из ближайшего цикла или switch — break;
8338   Ветка detail::Classifier::LONG
8339   Ветка detail::Classifier::SHORT
8340   Ветка detail::Classifier::WINDOWS_STYLE
8342     Вызывает _parse_arg(args, classifier)
8343     Выходит из ближайшего цикла или switch — break;
8344   Ветка detail::Classifier::NONE
8346     Записывает в retval значение _parse_positional(args, false)
8347     Если (retval && positionals_at_end_)
8348       Записывает в positional_only значение true
8350     Выходит из ближайшего цикла или switch — break;
8352   Ветка default
8353     Выбрасывает исключение — throw HorribleError("unrecognized classifier (you should not see this!)");
8356 Возвращает retval
```

<a id="sym-762044"></a>

## pxr_CLI::CLI::App::_count_remaining_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8359 · function

```
CLI11_NODISCARD CLI11_INLINE std::size_t pxr_CLI::CLI::App::_count_remaining_positionals(bool required_only) const
```

Границы Ctags · строки 8359–8369

```
8360 Объявляет — std::size_t retval = 0;
8361 Перебор — for(const Option_p &opt : options_)
8362   Если (opt->get_positional() && (!required_only || opt->get_required()))
8363     Если (opt->get_items_expected_min() > 0 && static_cast<int>(opt->count()) < opt->get_items_expected_min())
8364       Обновляет retval операцией += с static_cast<std::size_t>(opt->get_items_expected_min()) - opt->count()
8368 Возвращает retval
```

<a id="sym-762045"></a>

## pxr_CLI::CLI::App::_has_remaining_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8371 · function

```
CLI11_NODISCARD CLI11_INLINE bool pxr_CLI::CLI::App::_has_remaining_positionals() const
```

AST · строки 8371–8379

```
8372 Перебор — for(const Option_p &opt : options_)
8373   Если (opt->get_positional() && ((static_cast<int>(opt->count()) < opt->get_items_expected_min())))
8374     Возвращает true
8378 Возвращает false
```

<a id="sym-762046"></a>

## pxr_CLI::CLI::App::_parse_positional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8381 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::_parse_positional(std::vector<std::string> & args,bool haltOnSubcommand)
```

AST · строки 8381–8503

```
8383 Объявляет — const std::string &positional = args.back();
8385 Если (positionals_at_end_)
8387   Объявляет — auto arg_rem = args.size();
8388   Объявляет — auto remreq = _count_remaining_positionals(true);
8389   Если (arg_rem <= remreq)
8390     Перебор — for(const Option_p &opt : options_)
8391       Если (opt->get_positional() && opt->required_)
8392         Если (static_cast<int>(opt->count()) < opt->get_items_expected_min())
8393           Если (validate_positionals_)
8394             Объявляет — std::string pos = positional;
8395             Записывает в pos значение opt->_validate(pos, 0)
8396             Если (!pos.empty())
8397               Переходит к следующей итерации — continue;
8401           Вызывает parse_order_.push_back(opt.get())
8403           Если (opt->get_inject_separator())
8404             Если (!opt->results().empty() && !opt->results().back().empty())
8405               Вызывает opt->add_result(std::string{})
8408           Если (opt->get_trigger_on_parse() && opt->current_option_state_ == Option::option_state::callback_run)
8410             Вызывает opt->clear()
8412           Вызывает opt->add_result(positional)
8413           Если (opt->get_trigger_on_parse())
8414             Вызывает opt->run_callback()
8416           Вызывает args.pop_back()
8417           Возвращает true
8423 Перебор — for(const Option_p &opt : options_)
8425   Если (opt->get_positional() && (static_cast<int>(opt->count()) < opt->get_items_expected_min() || opt->get_allow_extra_args()))
8427     Если (validate_positionals_)
8428       Объявляет — std::string pos = positional;
8429       Записывает в pos значение opt->_validate(pos, 0)
8430       Если (!pos.empty())
8431         Переходит к следующей итерации — continue;
8434     Если (opt->get_inject_separator())
8435       Если (!opt->results().empty() && !opt->results().back().empty())
8436         Вызывает opt->add_result(std::string{})
8439     Если (opt->get_trigger_on_parse() && opt->current_option_state_ == Option::option_state::callback_run)
8440       Вызывает opt->clear()
8442     Вызывает opt->add_result(positional)
8443     Если (opt->get_trigger_on_parse())
8444       Вызывает opt->run_callback()
8446     Вызывает parse_order_.push_back(opt.get())
8447     Вызывает args.pop_back()
8448     Возвращает true
8452 Перебор — for(auto &subc : subcommands_)
8453   Если ((subc->name_.empty()) && (!subc->disabled_))
8454     Если (subc->_parse_positional(args, false))
8455       Если (!subc->pre_parse_called_)
8456         Вызывает subc->_trigger_pre_parse(args.size())
8458       Возвращает true
8463 Если (parent_ != nullptr && fallthrough_)
8464   Возвращает _get_fallthrough_parent()->_parse_positional(args, static_cast<bool>(parse_complete_callback_))
8467 Объявляет — auto *com = _find_subcommand(args.back(), true, false);
8468 Если (com != nullptr && (require_subcommand_max_ == 0 || require_subcommand_max_ > parsed_subcommands_.size()))
8469   Если (haltOnSubcommand)
8470     Возвращает false
8472   Вызывает args.pop_back()
8473   Вызывает com->_parse(args)
8474   Возвращает true
8478 Объявляет — auto *parent_app = (parent_ != nullptr) ? _get_fallthrough_parent() : this;
8479 Записывает в com значение parent_app->_find_subcommand(args.back(), true, false)
8480 Если (com != nullptr && (com->parent_->require_subcommand_max_ == 0 || com->parent_->require_subcommand_max_ > com->parent_->parsed_subcommands_.size()))
8482   Возвращает false
8485 Если (positionals_at_end_)
8486   Выбрасывает исключение — throw CLI::ExtrasError(name_, args);
8489 Если (parent_ != nullptr && name_.empty())
8490   Возвращает false
8493 Вызывает _move_to_missing(detail::Classifier::NONE, positional)
8494 Вызывает args.pop_back()
8495 Если (prefix_command_)
8496   Цикл с условием — while(!args.empty())
8497     Вызывает _move_to_missing(detail::Classifier::NONE, args.back())
8498     Вызывает args.pop_back()
8502 Возвращает true
```

<a id="sym-762047"></a>

## pxr_CLI::CLI::App::_find_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8506 · function

```
CLI11_NODISCARD CLI11_INLINE App * pxr_CLI::CLI::App::_find_subcommand(const std::string & subc_name,bool ignore_disabled,bool ignore_used) const
```

AST · строки 8506–8522

```
8507 Перебор — for(const App_p &com : subcommands_)
8508   Если (com->disabled_ && ignore_disabled)
8509     Переходит к следующей итерации — continue;
8510   Если (com->get_name().empty())
8511     Объявляет — auto *subc = com->_find_subcommand(subc_name, ignore_disabled, ignore_used);
8512     Если (subc != nullptr)
8513       Возвращает subc
8516   Если (com->check_name(subc_name))
8517     Если ((!*com) || !ignore_used)
8518       Возвращает com.get()
8521 Возвращает nullptr
```

<a id="sym-762048"></a>

## pxr_CLI::CLI::App::_parse_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8524 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::_parse_subcommand(std::vector<std::string> & args)
```

AST · строки 8524–8550

```
8525 Если (_count_remaining_positionals(/* required */ true) > 0)
8526   Вызывает _parse_positional(args, false)
8527   Возвращает true
8529 Объявляет — auto *com = _find_subcommand(args.back(), true, true);
8530 Если (com != nullptr)
8531   Вызывает args.pop_back()
8532   Если (!com->silent_)
8533     Вызывает parsed_subcommands_.push_back(com)
8535   Вызывает com->_parse(args)
8536   Объявляет — auto *parent_app = com->parent_;
8537   Цикл с условием — while(parent_app != this)
8538     Вызывает parent_app->_trigger_pre_parse(args.size())
8539     Если (!com->silent_)
8540       Вызывает parent_app->parsed_subcommands_.push_back(com)
8542     Записывает в parent_app значение parent_app->parent_
8544   Возвращает true
8547 Если (parent_ == nullptr)
8548   Выбрасывает исключение — throw HorribleError("Subcommand " + args.back() + " missing");
8549 Возвращает false
```

<a id="sym-762049"></a>

## pxr_CLI::CLI::App::_parse_arg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8552 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::_parse_arg(std::vector<std::string> & args,detail::Classifier current_type)
```

AST · строки 8552–8721

```
8554 Объявляет — std::string current = args.back();
8556 Объявляет — std::string arg_name;
8557 Объявляет — std::string value;
8558 Объявляет — std::string rest;
8560 Выбор ветви — switch(current_type)
8561   Ветка detail::Classifier::LONG
8562     Если (!detail::split_long(current, arg_name, value))
8563       Выбрасывает исключение — throw HorribleError("Long parsed but missing (you should not see this):" + args.back());
8564     Выходит из ближайшего цикла или switch — break;
8565   Ветка detail::Classifier::SHORT
8566     Если (!detail::split_short(current, arg_name, rest))
8567       Выбрасывает исключение — throw HorribleError("Short parsed but missing! You should not see this");
8568     Выходит из ближайшего цикла или switch — break;
8569   Ветка detail::Classifier::WINDOWS_STYLE
8570     Если (!detail::split_windows_style(current, arg_name, value))
8571       Выбрасывает исключение — throw HorribleError("windows option parsed but missing! You should not see this");
8572     Выходит из ближайшего цикла или switch — break;
8573   Ветка detail::Classifier::SUBCOMMAND
8574   Ветка detail::Classifier::SUBCOMMAND_TERMINATOR
8575   Ветка detail::Classifier::POSITIONAL_MARK
8576   Ветка detail::Classifier::NONE
8577   Ветка default
8578     Выбрасывает исключение — throw HorribleError("parsing got called with invalid option! You should not see this");
8581 Объявляет — auto op_ptr = std::find_if(std::begin(options_), std::end(options_), [arg_name, current_type](const Option_p &opt) { if(current_type == detail::Classifier::LONG) return opt->check_lname(arg_name); if(current_type == detail::Classifier::SHORT) return opt->check_sname(arg_name); // this will only get called for detail::Classifier::WINDOWS_STYLE return opt->check_lname(arg_name) || opt->check_sname(arg_name); });
8591 Если (op_ptr == std::end(options_))
8592   Перебор — for(auto &subc : subcommands_)
8593     Если (subc->name_.empty() && !subc->disabled_)
8594       Если (subc->_parse_arg(args, current_type))
8595         Если (!subc->pre_parse_called_)
8596           Вызывает subc->_trigger_pre_parse(args.size())
8598         Возвращает true
8604   Если (parent_ != nullptr && name_.empty())
8605     Возвращает false
8609   Если (parent_ != nullptr && fallthrough_)
8610     Возвращает _get_fallthrough_parent()->_parse_arg(args, current_type)
8613   Вызывает args.pop_back()
8614   Вызывает _move_to_missing(current_type, current)
8615   Возвращает true
8618 Вызывает args.pop_back()
8621 Объявляет — Option_p &op = *op_ptr;
8623 Если (op->get_inject_separator())
8624   Если (!op->results().empty() && !op->results().back().empty())
8625     Вызывает op->add_result(std::string{})
8628 Если (op->get_trigger_on_parse() && op->current_option_state_ == Option::option_state::callback_run)
8629   Вызывает op->clear()
8631 Объявляет — int min_num = (std::min)(op->get_type_size_min(), op->get_items_expected_min());
8632 Объявляет — int max_num = op->get_items_expected_max();
8635 Если (max_num >= detail::expected_max_vector_size / 16 && !op->get_allow_extra_args())
8636   Объявляет — auto tmax = op->get_type_size_max();
8637   Записывает в max_num значение detail::checked_multiply(tmax, op->get_expected_min()) ? tmax : detail::expected_max_vector_size
8640 Объявляет — int collected = 0;
8641 Объявляет — int result_count = 0;
8643 Если (max_num == 0)
8644   Объявляет — auto res = op->get_flag_value(arg_name, value);
8645   Вызывает op->add_result(res)
8646   Вызывает parse_order_.push_back(op.get())
8647 Иначе
8647   Если (!value.empty())
8648     Вызывает op->add_result(value, result_count)
8649     Вызывает parse_order_.push_back(op.get())
8650     Обновляет collected операцией += с result_count
8652   Иначе
8652     Если (!rest.empty())
8653       Вызывает op->add_result(rest, result_count)
8654       Вызывает parse_order_.push_back(op.get())
8655       Записывает в rest значение ""
8656       Обновляет collected операцией += с result_count
8660 Цикл с условием — while(min_num > collected && !args.empty())
8661   Объявляет — std::string current_ = args.back();
8662   Вызывает args.pop_back()
8663   Вызывает op->add_result(current_, result_count)
8664   Вызывает parse_order_.push_back(op.get())
8665   Обновляет collected операцией += с result_count
8668 Если (min_num > collected)
8669   Выбрасывает исключение — throw ArgumentMismatch::TypedAtLeast(op->get_name(), min_num, op->get_type_name());
8673 Если (max_num > collected || op->get_allow_extra_args())
8674   Объявляет — auto remreqpos = _count_remaining_positionals(true);
8676   Цикл с условием — while((collected < max_num || op->get_allow_extra_args()) && !args.empty() && _recognize(args.back(), false) == detail::Classifier::NONE)
8679     Если (remreqpos >= args.size())
8680       Выходит из ближайшего цикла или switch — break;
8682     Если (validate_optional_arguments_)
8683       Объявляет — std::string arg = args.back();
8684       Записывает в arg значение op->_validate(arg, 0)
8685       Если (!arg.empty())
8686         Выходит из ближайшего цикла или switch — break;
8689     Вызывает op->add_result(args.back(), result_count)
8690     Вызывает parse_order_.push_back(op.get())
8691     Вызывает args.pop_back()
8692     Обновляет collected операцией += с result_count
8696   Если (!args.empty() && _recognize(args.back()) == detail::Classifier::POSITIONAL_MARK)
8697     Вызывает args.pop_back()
8699   Если (min_num == 0 && max_num > 0 && collected == 0)
8700     Объявляет — auto res = op->get_flag_value(arg_name, std::string{});
8701     Вызывает op->add_result(res)
8702     Вызывает parse_order_.push_back(op.get())
8706 Если (min_num > 0 && (collected % op->get_type_size_max()) != 0)
8707   Если (op->get_type_size_max() != op->get_type_size_min())
8708     Вызывает op->add_result(std::string{})
8709   Иначе
8710     Выбрасывает исключение — throw ArgumentMismatch::PartialType(op->get_name(), op->get_type_size_min(), op->get_type_name());
8713 Если (op->get_trigger_on_parse())
8714   Вызывает op->run_callback()
8716 Если (!rest.empty())
8717   Записывает в rest значение "-" + rest
8718   Вызывает args.push_back(rest)
8720 Возвращает true
```

<a id="sym-762050"></a>

## pxr_CLI::CLI::App::_parse_arg::__anon06fa16e45102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8581 · function

```
pxr_CLI::CLI::App::_parse_arg::__anon06fa16e45102(const Option_p &opt)
```

Лямбда AST · строки 8581–8588

```
8581 Захват лямбды — [arg_name, current_type]
8582 Если (current_type == detail::Classifier::LONG)
8583   Возвращает opt->check_lname(arg_name)
8584 Если (current_type == detail::Classifier::SHORT)
8585   Возвращает opt->check_sname(arg_name)
8587 Возвращает opt->check_lname(arg_name) || opt->check_sname(arg_name)
```

<a id="sym-762051"></a>

## pxr_CLI::CLI::App::_trigger_pre_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8723 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_trigger_pre_parse(std::size_t remaining_args)
```

AST · строки 8723–8739

```
8724 Если (!pre_parse_called_)
8725   Записывает в pre_parse_called_ значение true
8726   Если (pre_parse_callback_)
8727     Вызывает pre_parse_callback_(remaining_args)
8729 Иначе
8729   Если (immediate_callback_)
8730     Если (!name_.empty())
8731       Объявляет — auto pcnt = parsed_;
8732       Объявляет — auto extras = std::move(missing_);
8733       Вызывает clear()
8734       Записывает в parsed_ значение pcnt
8735       Записывает в pre_parse_called_ значение true
8736       Записывает в missing_ значение std::move(extras)
```

<a id="sym-762052"></a>

## pxr_CLI::CLI::App::_get_fallthrough_parent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8741 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::_get_fallthrough_parent()
```

AST · строки 8741–8750

```
8742 Если (parent_ == nullptr)
8743   Выбрасывает исключение — throw(HorribleError("No Valid parent"));
8745 Объявляет — auto *fallthrough_parent = parent_;
8746 Цикл с условием — while((fallthrough_parent->parent_ != nullptr) && (fallthrough_parent->get_name().empty()))
8747   Записывает в fallthrough_parent значение fallthrough_parent->parent_
8749 Возвращает fallthrough_parent
```

<a id="sym-762053"></a>

## pxr_CLI::CLI::App::_compare_subcommand_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8752 · function

```
CLI11_NODISCARD CLI11_INLINE const std::string & pxr_CLI::CLI::App::_compare_subcommand_names(const App & subcom,const App & base) const
```

Границы Ctags · строки 8752–8801

```
8754 Объявляет — static const std::string estring;
8755 Если (subcom.disabled_)
8756   Возвращает estring
8758 Перебор — for(const auto &subc : base.subcommands_)
8759   Если (subc.get() != &subcom)
8760     Если (subc->disabled_)
8761       Переходит к следующей итерации — continue;
8763     Если (!subcom.get_name().empty())
8764       Если (subc->check_name(subcom.get_name()))
8765         Возвращает subcom.get_name()
8768     Если (!subc->get_name().empty())
8769       Если (subcom.check_name(subc->get_name()))
8770         Возвращает subc->get_name()
8773     Перебор — for(const auto &les : subcom.aliases_)
8774       Если (subc->check_name(les))
8775         Возвращает les
8779     Перебор — for(const auto &les : subc->aliases_)
8780       Если (subcom.check_name(les))
8781         Возвращает les
8785     Если (subc->get_name().empty())
8786       Объявляет — const auto &cmpres = _compare_subcommand_names(subcom, *subc);
8787       Если (!cmpres.empty())
8788         Возвращает cmpres
8792     Если (subcom.get_name().empty())
8793       Объявляет — const auto &cmpres = _compare_subcommand_names(*subc, subcom);
8794       Если (!cmpres.empty())
8795         Возвращает cmpres
8800 Возвращает estring
```

<a id="sym-762054"></a>

## pxr_CLI::CLI::App::_move_to_missing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8803 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_move_to_missing(detail::Classifier val_type,const std::string & val)
```

AST · строки 8803–8817

```
8804 Если (allow_extras_ || subcommands_.empty())
8805   Вызывает missing_.emplace_back(val_type, val)
8806   Завершает вызов без значения
8809 Перебор — for(auto &subc : subcommands_)
8810   Если (subc->name_.empty() && subc->allow_extras_)
8811     Вызывает subc->missing_.emplace_back(val_type, val)
8812     Завершает вызов без значения
8816 Вызывает missing_.emplace_back(val_type, val)
```

<a id="sym-762055"></a>

## pxr_CLI::CLI::App::_move_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8819 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::_move_option(Option * opt,App * app)
```

AST · строки 8819–8856

```
8820 Если (opt == nullptr)
8821   Выбрасывает исключение — throw OptionNotFound("the option is NULL");
8824 Объявляет — bool found = false;
8825 Перебор — for(auto &subc : subcommands_)
8826   Если (app == subc.get())
8827     Записывает в found значение true
8830 Если (!found)
8831   Выбрасывает исключение — throw OptionNotFound("The Given app is not a subcommand");
8834 Если ((help_ptr_ == opt) || (help_all_ptr_ == opt))
8835   Выбрасывает исключение — throw OptionAlreadyAdded("cannot move help options");
8837 Если (config_ptr_ == opt)
8838   Выбрасывает исключение — throw OptionAlreadyAdded("cannot move config file options");
8840 Объявляет — auto iterator = std::find_if(std::begin(options_), std::end(options_), [opt](const Option_p &v) { return v.get() == opt; });
8842 Если (iterator != std::end(options_))
8843   Объявляет — const auto &opt_p = *iterator;
8844   Если (std::find_if(std::begin(app->options_), std::end(app->options_), [&opt_p](const Option_p &v) { return (*v == *opt_p); }) == std::end(app->options_))
8848     Вызывает app->options_.push_back(std::move(*iterator))
8849     Вызывает options_.erase(iterator)
8850   Иначе
8851     Выбрасывает исключение — throw OptionAlreadyAdded("option was not located: " + opt->get_name());
8853 Иначе
8854   Выбрасывает исключение — throw OptionNotFound("could not locate the given Option");
```

<a id="sym-762056"></a>

## pxr_CLI::CLI::App::_move_option::__anon06fa16e45202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8841 · function

```
pxr_CLI::CLI::App::_move_option::__anon06fa16e45202(const Option_p &v)
```

Лямбда AST · строки 8841–8841

```
8841 Захват лямбды — [opt]
8841 Возвращает v.get() == opt
```

<a id="sym-762057"></a>

## pxr_CLI::CLI::App::_move_option::__anon06fa16e45302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8844 · function

```
pxr_CLI::CLI::App::_move_option::__anon06fa16e45302(const Option_p &v)
```

Лямбда AST · строки 8844–8846

```
8844 Захват лямбды — [&opt_p]
8845 Возвращает (*v == *opt_p)
```

<a id="sym-762058"></a>

## pxr_CLI::CLI::TriggerOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8858 · function

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOn(App * trigger_app,App * app_to_enable)
```

AST · строки 8858–8862

```
8859 Вызывает app_to_enable->enabled_by_default(false)
8860 Вызывает app_to_enable->disabled_by_default()
8861 Вызывает trigger_app->preparse_callback([app_to_enable](std::size_t) { app_to_enable->disabled(false); })
```

<a id="sym-762059"></a>

## pxr_CLI::CLI::TriggerOn::__anon06fa16e45402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8861 · function

```
pxr_CLI::CLI::TriggerOn::__anon06fa16e45402(std::size_t)
```

Лямбда AST · строки 8861–8861

```
8861 Захват лямбды — [app_to_enable]
8861 Вызывает app_to_enable->disabled(false)
```

<a id="sym-762060"></a>

## pxr_CLI::CLI::TriggerOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8864 · function

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOn(App * trigger_app,std::vector<App * > apps_to_enable)
```

AST · строки 8864–8875

```
8865 Перебор — for(auto &app : apps_to_enable)
8866   Вызывает app->enabled_by_default(false)
8867   Вызывает app->disabled_by_default()
8870 Вызывает trigger_app->preparse_callback([apps_to_enable](std::size_t) { for(const auto &app : apps_to_enable) { app->disabled(false); } })
```

<a id="sym-762061"></a>

## pxr_CLI::CLI::TriggerOn::__anon06fa16e45502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8870 · function

```
pxr_CLI::CLI::TriggerOn::__anon06fa16e45502(std::size_t)
```

Лямбда AST · строки 8870–8874

```
8870 Захват лямбды — [apps_to_enable]
8871 Перебор — for(const auto &app : apps_to_enable)
8872   Вызывает app->disabled(false)
```

<a id="sym-762062"></a>

## pxr_CLI::CLI::TriggerOff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8877 · function

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOff(App * trigger_app,App * app_to_enable)
```

AST · строки 8877–8881

```
8878 Вызывает app_to_enable->disabled_by_default(false)
8879 Вызывает app_to_enable->enabled_by_default()
8880 Вызывает trigger_app->preparse_callback([app_to_enable](std::size_t) { app_to_enable->disabled(); })
```

<a id="sym-762063"></a>

## pxr_CLI::CLI::TriggerOff::__anon06fa16e45602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8880 · function

```
pxr_CLI::CLI::TriggerOff::__anon06fa16e45602(std::size_t)
```

Лямбда AST · строки 8880–8880

```
8880 Захват лямбды — [app_to_enable]
8880 Вызывает app_to_enable->disabled()
```

<a id="sym-762064"></a>

## pxr_CLI::CLI::TriggerOff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8883 · function

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOff(App * trigger_app,std::vector<App * > apps_to_enable)
```

AST · строки 8883–8894

```
8884 Перебор — for(auto &app : apps_to_enable)
8885   Вызывает app->disabled_by_default(false)
8886   Вызывает app->enabled_by_default()
8889 Вызывает trigger_app->preparse_callback([apps_to_enable](std::size_t) { for(const auto &app : apps_to_enable) { app->disabled(); } })
```

<a id="sym-762065"></a>

## pxr_CLI::CLI::TriggerOff::__anon06fa16e45702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8889 · function

```
pxr_CLI::CLI::TriggerOff::__anon06fa16e45702(std::size_t)
```

Лямбда AST · строки 8889–8893

```
8889 Захват лямбды — [apps_to_enable]
8890 Перебор — for(const auto &app : apps_to_enable)
8891   Вызывает app->disabled()
```

<a id="sym-762066"></a>

## pxr_CLI::CLI::deprecate_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8896 · function

```
CLI11_INLINE void pxr_CLI::CLI::deprecate_option(Option * opt,const std::string & replacement)
```

AST · строки 8896–8908

```
8897 Объявляет — Validator deprecate_warning{[opt, replacement](std::string &) { std::cout << opt->get_name() << " is deprecated please use '" << replacement << "' instead\n"; return std::string(); }, "DEPRECATED"};
8903 Вызывает deprecate_warning.application_index(0)
8904 Вызывает opt->check(deprecate_warning)
8905 Если (!replacement.empty())
8906   Вызывает opt->description(opt->get_description() + " DEPRECATED: please use '" + replacement + "' instead")
```

<a id="sym-762067"></a>

## pxr_CLI::CLI::deprecate_option::__anon06fa16e45802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8897 · function

```
pxr_CLI::CLI::deprecate_option::__anon06fa16e45802()
```

Лямбда AST · строки 8897–8901

```
8897 Захват лямбды — [opt, replacement]
8898 Операция — std::cout << opt->get_name() << " is deprecated please use '" << replacement << "' instead\n"
8900 Возвращает std::string()
```

<a id="sym-762068"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8910 · function

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App * app,Option * opt)
```

AST · строки 8910–8932

```
8911 Объявляет — App temp;
8912 Объявляет — auto *option_copy = temp.add_option(opt->get_name(false, true)) ->type_size(opt->get_type_size_min(), opt->get_type_size_max()) ->expected(opt->get_expected_min(), opt->get_expected_max()) ->allow_extra_args(opt->get_allow_extra_args());
8917 Вызывает app->remove_option(opt)
8918 Объявляет — auto *opt2 = app->add_option(option_copy->get_name(false, true), "option has been retired and has no effect") ->type_name("RETIRED") ->default_str("RETIRED") ->type_size(option_copy->get_type_size_min(), option_copy->get_type_size_max()) ->expected(option_copy->get_expected_min(), option_copy->get_expected_max()) ->allow_extra_args(option_copy->get_allow_extra_args());
8925 Объявляет — Validator retired_warning{[opt2](std::string &) { std::cout << "WARNING " << opt2->get_name() << " is retired and has no effect\n"; return std::string(); }, ""};
8930 Вызывает retired_warning.application_index(0)
8931 Вызывает opt2->check(retired_warning)
```

<a id="sym-762069"></a>

## pxr_CLI::CLI::retire_option::__anon06fa16e45902

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8925 · function

```
pxr_CLI::CLI::retire_option::__anon06fa16e45902()
```

Лямбда AST · строки 8925–8928

```
8925 Захват лямбды — [opt2]
8926 Операция — std::cout << "WARNING " << opt2->get_name() << " is retired and has no effect\n"
8927 Возвращает std::string()
```

<a id="sym-762070"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8934 · function

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App & app,Option * opt)
```

Передаёт управление retire_option с аргументами &app, opt. Сам вызов записан как отдельная инструкция.

AST · строки 8934–8934

```
8934 Вызывает retire_option(&app, opt)
```

<a id="sym-762071"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8936 · function

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App * app,const std::string & option_name)
```

AST · строки 8936–8954

```
8938 Объявляет — auto *opt = app->get_option_no_throw(option_name);
8939 Если (opt != nullptr)
8940   Вызывает retire_option(app, opt)
8941   Завершает вызов без значения
8943 Объявляет — auto *opt2 = app->add_option(option_name, "option has been retired and has no effect") ->type_name("RETIRED") ->expected(0, 1) ->default_str("RETIRED");
8947 Объявляет — Validator retired_warning{[opt2](std::string &) { std::cout << "WARNING " << opt2->get_name() << " is retired and has no effect\n"; return std::string(); }, ""};
8952 Вызывает retired_warning.application_index(0)
8953 Вызывает opt2->check(retired_warning)
```

<a id="sym-762072"></a>

## pxr_CLI::CLI::retire_option::__anon06fa16e45a02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8947 · function

```
pxr_CLI::CLI::retire_option::__anon06fa16e45a02()
```

Лямбда AST · строки 8947–8950

```
8947 Захват лямбды — [opt2]
8948 Операция — std::cout << "WARNING " << opt2->get_name() << " is retired and has no effect\n"
8949 Возвращает std::string()
```

<a id="sym-762073"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8956 · function

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App & app,const std::string & option_name)
```

Передаёт управление retire_option с аргументами &app, option_name. Сам вызов записан как отдельная инструкция.

AST · строки 8956–8956

```
8956 Вызывает retire_option(&app, option_name)
```

<a id="sym-762074"></a>

## pxr_CLI::CLI::FailureMessage::simple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8960 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::FailureMessage::simple(const App * app,const Error & e)
```

Границы Ctags · строки 8960–8976

```
8961 Объявляет — std::string header = std::string(e.what()) + "\n";
8962 Объявляет — std::vector<std::string> names;
8965 Если (app->get_help_ptr() != nullptr)
8966   Вызывает names.push_back(app->get_help_ptr()->get_name())
8968 Если (app->get_help_all_ptr() != nullptr)
8969   Вызывает names.push_back(app->get_help_all_ptr()->get_name())
8972 Если (!names.empty())
8973   Обновляет header операцией += с "Run with " + detail::join(names, " or ") + " for more information.\n"
8975 Возвращает header
```

<a id="sym-762075"></a>

## pxr_CLI::CLI::FailureMessage::help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8978 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::FailureMessage::help(const App * app,const Error & e)
```

Границы Ctags · строки 8978–8982

```
8979 Объявляет — std::string header = std::string("ERROR: ") + e.get_name() + ": " + e.what() + "\n";
8980 Обновляет header операцией += с app->help()
8981 Возвращает header
```

<a id="sym-762076"></a>

## pxr_CLI::CLI::detail::convert_arg_for_ini

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8991 · prototype

```
std::string pxr_CLI::CLI::detail::convert_arg_for_ini(const std::string & arg,char stringQuote='"',char characterQuote='\'')
```

Реализация для этой записи пока не установлена.

<a id="sym-762077"></a>

## pxr_CLI::CLI::detail::ini_join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 8994 · prototype

```
std::string pxr_CLI::CLI::detail::ini_join(const std::vector<std::string> & args,char sepChar=',',char arrayStart='[',char arrayEnd=']',char stringQuote='"',char characterQuote='\'')
```

Комментарий исходника

```
Comma separated join, adds quotes if needed
```

<a id="sym-762078"></a>

## pxr_CLI::CLI::detail::generate_parents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9001 · prototype

```
std::vector<std::string> pxr_CLI::CLI::detail::generate_parents(const std::string & section,std::string & name,char parentSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-762079"></a>

## pxr_CLI::CLI::detail::checkParentSegments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9004 · prototype

```
void pxr_CLI::CLI::detail::checkParentSegments(std::vector<ConfigItem> & output,const std::string & currentSection,char parentSeparator)
```

Комментарий исходника

```
assuming non default segments do a check on the close and open of the segments in a configItem structure
```

<a id="sym-762080"></a>

## pxr_CLI::CLI::detail::convert_arg_for_ini

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9012 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::detail::convert_arg_for_ini(const std::string & arg,char stringQuote,char characterQuote)
```

Границы Ctags · строки 9012–9053

```
9013 Если (arg.empty())
9014   Возвращает std::string(2, stringQuote)
9017 Если (arg == "true" || arg == "false" || arg == "nan" || arg == "inf")
9018   Возвращает arg
9021 Если (arg.compare(0, 2, "0x") != 0 && arg.compare(0, 2, "0X") != 0)
9022   Объявляет — double val = 0.0;
9023   Если (detail::lexical_cast(arg, val))
9024     Возвращает arg
9028 Если (arg.size() == 1)
9029   Возвращает std::string(1, characterQuote) + arg + characterQuote
9032 Если (arg.front() == '0')
9033   Если (arg[1] == 'x')
9034     Если (std::all_of(arg.begin() + 2, arg.end(), [](char x) { return (x >= '0' && x <= '9') || (x >= 'A' && x <= 'F') || (x >= 'a' && x <= 'f'); }))
9037       Возвращает arg
9039   Иначе
9039     Если (arg[1] == 'o')
9040       Если (std::all_of(arg.begin() + 2, arg.end(), [](char x) { return (x >= '0' && x <= '7'); }))
9041         Возвращает arg
9043     Иначе
9043       Если (arg[1] == 'b')
9044         Если (std::all_of(arg.begin() + 2, arg.end(), [](char x) { return (x == '0' || x == '1'); }))
9045           Возвращает arg
9049 Если (arg.find_first_of(stringQuote) == std::string::npos)
9050   Возвращает std::string(1, stringQuote) + arg + stringQuote
9052 Возвращает characterQuote + arg + characterQuote
```

<a id="sym-762081"></a>

## pxr_CLI::CLI::detail::convert_arg_for_ini::__anon06fa16e45b02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9034 · function

```
pxr_CLI::CLI::detail::convert_arg_for_ini::__anon06fa16e45b02(char x)
```

Лямбда AST · строки 9034–9036

```
9034 Захват лямбды — []
9035 Возвращает (x >= '0' && x <= '9') || (x >= 'A' && x <= 'F') || (x >= 'a' && x <= 'f')
```

<a id="sym-762082"></a>

## pxr_CLI::CLI::detail::convert_arg_for_ini::__anon06fa16e45c02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9040 · function

```
pxr_CLI::CLI::detail::convert_arg_for_ini::__anon06fa16e45c02(char x)
```

Лямбда AST · строки 9040–9040

```
9040 Захват лямбды — []
9040 Возвращает (x >= '0' && x <= '7')
```

<a id="sym-762083"></a>

## pxr_CLI::CLI::detail::convert_arg_for_ini::__anon06fa16e45d02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9044 · function

```
pxr_CLI::CLI::detail::convert_arg_for_ini::__anon06fa16e45d02(char x)
```

Лямбда AST · строки 9044–9044

```
9044 Захват лямбды — []
9044 Возвращает (x == '0' || x == '1')
```

<a id="sym-762084"></a>

## pxr_CLI::CLI::detail::ini_join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9055 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::detail::ini_join(const std::vector<std::string> & args,char sepChar,char arrayStart,char arrayEnd,char stringQuote,char characterQuote)
```

Границы Ctags · строки 9055–9079

```
9061 Объявляет — std::string joined;
9062 Если (args.size() > 1 && arrayStart != '\0')
9063   Вызывает joined.push_back(arrayStart)
9065 Объявляет — std::size_t start = 0;
9066 Перебор — for(const auto &arg : args)
9067   Если (start++ > 0)
9068     Вызывает joined.push_back(sepChar)
9069     Если (!std::isspace<char>(sepChar, std::locale()))
9070       Вызывает joined.push_back(' ')
9073   Вызывает joined.append(convert_arg_for_ini(arg, stringQuote, characterQuote))
9075 Если (args.size() > 1 && arrayEnd != '\0')
9076   Вызывает joined.push_back(arrayEnd)
9078 Возвращает joined
```

<a id="sym-762085"></a>

## pxr_CLI::CLI::detail::generate_parents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9082 · function

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::generate_parents(const std::string & section,std::string & name,char parentSeparator)
```

AST · строки 9082–9104

```
9083 Объявляет — std::vector<std::string> parents;
9084 Если (detail::to_lower(section) != "default")
9085   Если (section.find(parentSeparator) != std::string::npos)
9086     Записывает в parents значение detail::split(section, parentSeparator)
9087   Иначе
9088     Записывает в parents значение {section}
9091 Если (name.find(parentSeparator) != std::string::npos)
9092   Объявляет — std::vector<std::string> plist = detail::split(name, parentSeparator);
9093   Записывает в name значение plist.back()
9094   Вызывает detail::remove_quotes(name)
9095   Вызывает plist.pop_back()
9096   Вызывает parents.insert(parents.end(), plist.begin(), plist.end())
9100 Перебор — for(auto &parent : parents)
9101   Вызывает detail::remove_quotes(parent)
9103 Возвращает parents
```

<a id="sym-762086"></a>

## pxr_CLI::CLI::detail::checkParentSegments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9107 · function

```
CLI11_INLINE void pxr_CLI::CLI::detail::checkParentSegments(std::vector<ConfigItem> & output,const std::string & currentSection,char parentSeparator)
```

AST · строки 9107–9153

```
9109 Объявляет — std::string estring;
9110 Объявляет — auto parents = detail::generate_parents(currentSection, estring, parentSeparator);
9111 Если (!output.empty() && output.back().name == "--")
9112   Объявляет — std::size_t msize = (parents.size() > 1U) ? parents.size() : 2;
9113   Цикл с условием — while(output.back().parents.size() >= msize)
9114     Вызывает output.push_back(output.back())
9115     Вызывает output.back().parents.pop_back()
9118   Если (parents.size() > 1)
9119     Объявляет — std::size_t common = 0;
9120     Объявляет — std::size_t mpair = (std::min)(output.back().parents.size(), parents.size() - 1);
9121     Цикл — for(std::size_t ii = 0; ii < mpair; ++ii)
9122       Если (output.back().parents[ii] != parents[ii])
9123         Выходит из ближайшего цикла или switch — break;
9125       Операция — ++common
9127     Если (common == mpair)
9128       Вызывает output.pop_back()
9129     Иначе
9130       Цикл с условием — while(output.back().parents.size() > common + 1)
9131         Вызывает output.push_back(output.back())
9132         Вызывает output.back().parents.pop_back()
9135     Цикл — for(std::size_t ii = common; ii < parents.size() - 1; ++ii)
9136       Вызывает output.emplace_back()
9137       Вызывает output.back().parents.assign(parents.begin(), parents.begin() + static_cast<std::ptrdiff_t>(ii) + 1)
9138       Записывает в output.back().name значение "++"
9141 Иначе
9141   Если (parents.size() > 1)
9142     Цикл — for(std::size_t ii = 0; ii < parents.size() - 1; ++ii)
9143       Вызывает output.emplace_back()
9144       Вызывает output.back().parents.assign(parents.begin(), parents.begin() + static_cast<std::ptrdiff_t>(ii) + 1)
9145       Записывает в output.back().name значение "++"
9150 Вызывает output.emplace_back()
9151 Записывает в output.back().parents значение std::move(parents)
9152 Записывает в output.back().name значение "++"
```

<a id="sym-762087"></a>

## pxr_CLI::CLI::ConfigBase::from_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9156 · function

```
std::vector<ConfigItem> pxr_CLI::CLI::ConfigBase::from_config(std::istream & input) const
```

AST · строки 9156–9286

```
9157 Объявляет — std::string line;
9158 Объявляет — std::string currentSection = "default";
9159 Объявляет — std::string previousSection = "default";
9160 Объявляет — std::vector<ConfigItem> output;
9161 Объявляет — bool isDefaultArray = (arrayStart == '[' && arrayEnd == ']' && arraySeparator == ',');
9162 Объявляет — bool isINIArray = (arrayStart == '\0' || arrayStart == ' ') && arrayStart == arrayEnd;
9163 Объявляет — bool inSection{false};
9164 Объявляет — char aStart = (isINIArray) ? '[' : arrayStart;
9165 Объявляет — char aEnd = (isINIArray) ? ']' : arrayEnd;
9166 Объявляет — char aSep = (isINIArray && arraySeparator == ' ') ? ',' : arraySeparator;
9167 Объявляет — int currentSectionIndex{0};
9168 Цикл с условием — while(getline(input, line))
9169   Объявляет — std::vector<std::string> items_buffer;
9170   Объявляет — std::string name;
9172   Вызывает detail::trim(line)
9173   Объявляет — std::size_t len = line.length();
9175   Если (len < 3)
9176     Переходит к следующей итерации — continue;
9178   Если (line.front() == '[' && line.back() == ']')
9179     Если (currentSection != "default")
9181       Вызывает output.emplace_back()
9182       Записывает в output.back().parents значение detail::generate_parents(currentSection, name, parentSeparatorChar)
9183       Записывает в output.back().name значение "--"
9185     Записывает в currentSection значение line.substr(1, len - 2)
9187     Если (currentSection.size() > 1 && currentSection.front() == '[' && currentSection.back() == ']')
9188       Записывает в currentSection значение currentSection.substr(1, currentSection.size() - 2)
9190     Если (detail::to_lower(currentSection) == "default")
9191       Записывает в currentSection значение "default"
9192     Иначе
9193       Вызывает detail::checkParentSegments(output, currentSection, parentSeparatorChar)
9195     Записывает в inSection значение false
9196     Если (currentSection == previousSection)
9197       Операция — ++currentSectionIndex
9198     Иначе
9199       Записывает в currentSectionIndex значение 0
9200       Записывает в previousSection значение currentSection
9202     Переходит к следующей итерации — continue;
9206   Если (line.front() == ';' || line.front() == '#' || line.front() == commentChar)
9207     Переходит к следующей итерации — continue;
9211   Объявляет — auto pos = line.find(valueDelimiter);
9212   Если (pos != std::string::npos)
9213     Записывает в name значение detail::trim_copy(line.substr(0, pos))
9214     Объявляет — std::string item = detail::trim_copy(line.substr(pos + 1));
9215     Объявляет — auto cloc = item.find(commentChar);
9216     Если (cloc != std::string::npos)
9217       Вызывает item.erase(cloc, std::string::npos)
9218       Вызывает detail::trim(item)
9220     Если (item.size() > 1 && item.front() == aStart)
9221       Цикл — for(std::string multiline; item.back() != aEnd && std::getline(input, multiline);)
9222         Вызывает detail::trim(multiline)
9223         Обновляет item операцией += с multiline
9225       Записывает в items_buffer значение detail::split_up(item.substr(1, item.length() - 2), aSep)
9226     Иначе
9226       Если ((isDefaultArray || isINIArray) && item.find_first_of(aSep) != std::string::npos)
9227         Записывает в items_buffer значение detail::split_up(item, aSep)
9228       Иначе
9228         Если ((isDefaultArray || isINIArray) && item.find_first_of(' ') != std::string::npos)
9229           Записывает в items_buffer значение detail::split_up(item)
9230         Иначе
9231           Записывает в items_buffer значение {item}
9233   Иначе
9234     Записывает в name значение detail::trim_copy(line)
9235     Объявляет — auto cloc = name.find(commentChar);
9236     Если (cloc != std::string::npos)
9237       Вызывает name.erase(cloc, std::string::npos)
9238       Вызывает detail::trim(name)
9241     Записывает в items_buffer значение {"true"}
9243   Если (name.find(parentSeparatorChar) == std::string::npos)
9244     Вызывает detail::remove_quotes(name)
9247   Перебор — for(auto &it : items_buffer)
9248     Вызывает detail::remove_quotes(it)
9251   Объявляет — std::vector<std::string> parents = detail::generate_parents(currentSection, name, parentSeparatorChar);
9252   Если (parents.size() > maximumLayers)
9253     Переходит к следующей итерации — continue;
9255   Если (!configSection.empty() && !inSection)
9256     Если (parents.empty() || parents.front() != configSection)
9257       Переходит к следующей итерации — continue;
9259     Если (configIndex >= 0 && currentSectionIndex != configIndex)
9260       Переходит к следующей итерации — continue;
9262     Вызывает parents.erase(parents.begin())
9263     Записывает в inSection значение true
9265   Если (!output.empty() && name == output.back().name && parents == output.back().parents)
9266     Вызывает output.back().inputs.insert(output.back().inputs.end(), items_buffer.begin(), items_buffer.end())
9267   Иначе
9268     Вызывает output.emplace_back()
9269     Записывает в output.back().parents значение std::move(parents)
9270     Записывает в output.back().name значение std::move(name)
9271     Записывает в output.back().inputs значение std::move(items_buffer)
9274 Если (currentSection != "default")
9276   Объявляет — std::string ename;
9277   Вызывает output.emplace_back()
9278   Записывает в output.back().parents значение detail::generate_parents(currentSection, ename, parentSeparatorChar)
9279   Записывает в output.back().name значение "--"
9280   Цикл с условием — while(output.back().parents.size() > 1)
9281     Вызывает output.push_back(output.back())
9282     Вызывает output.back().parents.pop_back()
9285 Возвращает output
```

<a id="sym-762088"></a>

## pxr_CLI::CLI::ConfigBase::to_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9289 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::ConfigBase::to_config(const App * app,bool default_also,bool write_description,std::string prefix) const
```

AST · строки 9289–9380

```
9290 Объявляет — std::stringstream out;
9291 Объявляет — std::string commentLead;
9292 Вызывает commentLead.push_back(commentChar)
9293 Вызывает commentLead.push_back(' ')
9295 Объявляет — std::vector<std::string> groups = app->get_groups();
9296 Объявляет — bool defaultUsed = false;
9297 Вызывает groups.insert(groups.begin(), std::string("Options"))
9298 Если (write_description && (app->get_configurable() || app->get_parent() == nullptr || app->get_name().empty()))
9299   Операция — out << commentLead << detail::fix_newlines(commentLead, app->get_description()) << '\n'
9301 Перебор — for(auto &group : groups)
9302   Если (group == "Options" || group.empty())
9303     Если (defaultUsed)
9304       Переходит к следующей итерации — continue;
9306     Записывает в defaultUsed значение true
9308   Если (write_description && group != "Options" && !group.empty())
9309     Операция — out << '\n' << commentLead << group << " Options\n"
9311   Перебор — for(const Option *opt : app->get_options({}))
9314     Если (opt->get_configurable())
9315       Если (opt->get_group() != group)
9316         Если (!(group == "Options" && opt->get_group().empty()))
9317           Переходит к следующей итерации — continue;
9320       Объявляет — std::string name = prefix + opt->get_single_name();
9321       Объявляет — std::string value = detail::ini_join( opt->reduced_results(), arraySeparator, arrayStart, arrayEnd, stringQuote, characterQuote);
9324       Если (value.empty() && default_also)
9325         Если (!opt->get_default_str().empty())
9326           Записывает в value значение detail::convert_arg_for_ini(opt->get_default_str(), stringQuote, characterQuote)
9327         Иначе
9327           Если (opt->get_expected_min() == 0)
9328             Записывает в value значение "false"
9329           Иначе
9329             Если (opt->get_run_callback_for_default())
9330               Записывает в value значение "\"\""
9334       Если (!value.empty())
9335         Если (!opt->get_fnames().empty())
9336           Записывает в value значение opt->get_flag_value(name, value)
9338         Если (write_description && opt->has_description())
9339           Операция — out << '\n'
9340           Операция — out << commentLead << detail::fix_newlines(commentLead, opt->get_description()) << '\n'
9342         Операция — out << name << valueDelimiter << value << '\n'
9347 Объявляет — auto subcommands = app->get_subcommands({});
9348 Перебор — for(const App *subcom : subcommands)
9349   Если (subcom->get_name().empty())
9350     Если (write_description && !subcom->get_group().empty())
9351       Операция — out << '\n' << commentLead << subcom->get_group() << " Options\n"
9353     Операция — out << to_config(subcom, default_also, write_description, prefix)
9357 Перебор — for(const App *subcom : subcommands)
9358   Если (!subcom->get_name().empty())
9359     Если (subcom->get_configurable() && app->got_subcommand(subcom))
9360       Если (!prefix.empty() || app->get_parent() == nullptr)
9361         Операция — out << '[' << prefix << subcom->get_name() << "]\n"
9362       Иначе
9363         Объявляет — std::string subname = app->get_name() + parentSeparatorChar + subcom->get_name();
9364         Объявляет — const auto *p = app->get_parent();
9365         Цикл с условием — while(p->get_parent() != nullptr)
9366           Записывает в subname значение p->get_name() + parentSeparatorChar + subname
9367           Записывает в p значение p->get_parent()
9369         Операция — out << '[' << subname << "]\n"
9371       Операция — out << to_config(subcom, default_also, write_description, "")
9372     Иначе
9373       Операция — out << to_config( subcom, default_also, write_description, prefix + subcom->get_name() + parentSeparatorChar)
9379 Возвращает out.str()
```

<a id="sym-762089"></a>

## pxr_CLI::CLI::Formatter::make_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9388 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_group(std::string group,bool is_positional,std::vector<const Option * > opts) const
```

AST · строки 9388–9397

```
9389 Объявляет — std::stringstream out;
9391 Операция — out << "\n" << group << ":\n"
9392 Перебор — for(const Option *opt : opts)
9393   Операция — out << make_option(opt, is_positional)
9396 Возвращает out.str()
```

<a id="sym-762090"></a>

## pxr_CLI::CLI::Formatter::make_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9399 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_positionals(const App * app) const
```

Границы Ctags · строки 9399–9407

```
9400 Объявляет — std::vector<const Option *> opts = app->get_options([](const Option *opt) { return !opt->get_group().empty() && opt->get_positional(); });
9403 Если (opts.empty())
9404   Возвращает {}
9406 Возвращает make_group(get_label("Positionals"), true, opts)
```

<a id="sym-762091"></a>

## pxr_CLI::CLI::Formatter::make_positionals::__anon06fa16e45e02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9401 · function

```
pxr_CLI::CLI::Formatter::make_positionals::__anon06fa16e45e02(const Option *opt)
```

Лямбда AST · строки 9401–9401

```
9401 Захват лямбды — []
9401 Возвращает !opt->get_group().empty() && opt->get_positional()
```

<a id="sym-762092"></a>

## pxr_CLI::CLI::Formatter::make_groups

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9409 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_groups(const App * app,AppFormatMode mode) const
```

Границы Ctags · строки 9409–9431

```
9410 Объявляет — std::stringstream out;
9411 Объявляет — std::vector<std::string> groups = app->get_groups();
9414 Перебор — for(const std::string &group : groups)
9415   Объявляет — std::vector<const Option *> opts = app->get_options([app, mode, &group](const Option *opt) { return opt->get_group() == group // Must be in the right group && opt->nonpositional() // Must not be a positional && (mode != AppFormatMode::Sub // If mode is Sub, then || (app->get_help_ptr() != opt // Ignore help pointer && app->get_help_all_ptr() != opt)); // Ignore help all pointer });
9422   Если (!group.empty() && !opts.empty())
9423     Операция — out << make_group(group, false, opts)
9425     Если (group != groups.back())
9426       Операция — out << "\n"
9430 Возвращает out.str()
```

<a id="sym-762093"></a>

## pxr_CLI::CLI::Formatter::make_groups::__anon06fa16e45f02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9415 · function

```
pxr_CLI::CLI::Formatter::make_groups::__anon06fa16e45f02(const Option *opt)
```

Лямбда AST · строки 9415–9421

```
9415 Захват лямбды — [app, mode, &group]
9416 Возвращает opt->get_group() == group // Must be in the right group && opt->nonpositional() // Must not be a positional && (mode != AppFormatMode::Sub // If mode is Sub, then || (app->get_help_ptr() != opt // Ignore help pointer && app->get_help_all_ptr() != opt))
```

<a id="sym-762094"></a>

## pxr_CLI::CLI::Formatter::make_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9433 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_description(const App * app) const
```

Границы Ctags · строки 9433–9457

```
9434 Объявляет — std::string desc = app->get_description();
9435 Объявляет — auto min_options = app->get_require_option_min();
9436 Объявляет — auto max_options = app->get_require_option_max();
9437 Если (app->get_required())
9438   Обновляет desc операцией += с " REQUIRED "
9440 Если ((max_options == min_options) && (min_options > 0))
9441   Если (min_options == 1)
9442     Обновляет desc операцией += с " \n[Exactly 1 of the following options is required]"
9443   Иначе
9444     Обновляет desc операцией += с " \n[Exactly " + std::to_string(min_options) + "options from the following list are required]"
9446 Иначе
9446   Если (max_options > 0)
9447     Если (min_options > 0)
9448       Обновляет desc операцией += с " \n[Between " + std::to_string(min_options) + " and " + std::to_string(max_options) + " of the follow options are required]"
9450     Иначе
9451       Обновляет desc операцией += с " \n[At most " + std::to_string(max_options) + " of the following options are allowed]"
9453   Иначе
9453     Если (min_options > 0)
9454       Обновляет desc операцией += с " \n[At least " + std::to_string(min_options) + " of the following options are required]"
9456 Возвращает (!desc.empty()) ? desc + "\n" : std::string{}
```

<a id="sym-762095"></a>

## pxr_CLI::CLI::Formatter::make_usage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9459 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_usage(const App * app,std::string name) const
```

Границы Ctags · строки 9459–9499

```
9460 Объявляет — std::stringstream out;
9462 Операция — out << get_label("Usage") << ":" << (name.empty() ? "" : " ") << name
9464 Объявляет — std::vector<std::string> groups = app->get_groups();
9467 Объявляет — std::vector<const Option *> non_pos_options = app->get_options([](const Option *opt) { return opt->nonpositional(); });
9469 Если (!non_pos_options.empty())
9470   Операция — out << " [" << get_label("OPTIONS") << "]"
9473 Объявляет — std::vector<const Option *> positionals = app->get_options([](const Option *opt) { return opt->get_positional(); });
9476 Если (!positionals.empty())
9478   Объявляет — std::vector<std::string> positional_names(positionals.size());
9479   Вызывает std::transform(positionals.begin(), positionals.end(), positional_names.begin(), [this](const Option *opt) { return make_option_usage(opt); })
9483   Операция — out << " " << detail::join(positional_names, " ")
9487 Если (!app->get_subcommands( [](const CLI::App *subc) { return ((!subc->get_disabled()) && (!subc->get_name().empty())); }) .empty())
9490   Операция — out << " " << (app->get_require_subcommand_min() == 0 ? "[" : "") << get_label(app->get_require_subcommand_max() < 2 || app->get_require_subcommand_min() > 1 ? "SUBCOMMAND" : "SUBCOMMANDS") << (app->get_require_subcommand_min() == 0 ? "]" : "")
9496 Операция — out << std::endl
9498 Возвращает out.str()
```

<a id="sym-762096"></a>

## pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46002

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9468 · function

```
pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46002(const Option *opt)
```

Лямбда AST · строки 9468–9468

```
9468 Захват лямбды — []
9468 Возвращает opt->nonpositional()
```

<a id="sym-762097"></a>

## pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9473 · function

```
pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46102(const Option *opt)
```

Лямбда AST · строки 9473–9473

```
9473 Захват лямбды — []
9473 Возвращает opt->get_positional()
```

<a id="sym-762098"></a>

## pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9479 · function

```
pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46202(const Option *opt)
```

Лямбда AST · строки 9479–9481

```
9479 Захват лямбды — [this]
9480 Возвращает make_option_usage(opt)
```

<a id="sym-762099"></a>

## pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9488 · function

```
pxr_CLI::CLI::Formatter::make_usage::__anon06fa16e46302(const CLI::App *subc)
```

Лямбда AST · строки 9488–9488

```
9488 Захват лямбды — []
9488 Возвращает ((!subc->get_disabled()) && (!subc->get_name().empty()))
```

<a id="sym-762100"></a>

## pxr_CLI::CLI::Formatter::make_footer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9501 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_footer(const App * app) const
```

Границы Ctags · строки 9501–9507

```
9502 Объявляет — std::string footer = app->get_footer();
9503 Если (footer.empty())
9504   Возвращает std::string{}
9506 Возвращает "\n" + footer + "\n"
```

<a id="sym-762101"></a>

## pxr_CLI::CLI::Formatter::make_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9509 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_help(const App * app,std::string name,AppFormatMode mode) const
```

Границы Ctags · строки 9509–9531

```
9513 Если (mode == AppFormatMode::Sub)
9514   Возвращает make_expanded(app)
9516 Объявляет — std::stringstream out;
9517 Если ((app->get_name().empty()) && (app->get_parent() != nullptr))
9518   Если (app->get_group() != "Subcommands")
9519     Операция — out << app->get_group() << ':'
9523 Операция — out << make_description(app)
9524 Операция — out << make_usage(app, name)
9525 Операция — out << make_positionals(app)
9526 Операция — out << make_groups(app, mode)
9527 Операция — out << make_subcommands(app, mode)
9528 Операция — out << make_footer(app)
9530 Возвращает out.str()
```

<a id="sym-762102"></a>

## pxr_CLI::CLI::Formatter::make_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9533 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_subcommands(const App * app,AppFormatMode mode) const
```

Границы Ctags · строки 9533–9573

```
9534 Объявляет — std::stringstream out;
9536 Объявляет — std::vector<const App *> subcommands = app->get_subcommands({});
9539 Объявляет — std::vector<std::string> subcmd_groups_seen;
9540 Перебор — for(const App *com : subcommands)
9541   Если (com->get_name().empty())
9542     Если (!com->get_group().empty())
9543       Операция — out << make_expanded(com)
9545     Переходит к следующей итерации — continue;
9547   Объявляет — std::string group_key = com->get_group();
9548   Если (!group_key.empty() && std::find_if(subcmd_groups_seen.begin(), subcmd_groups_seen.end(), [&group_key](std::string a) { return detail::to_lower(a) == detail::to_lower(group_key); }) == subcmd_groups_seen.end())
9552     Вызывает subcmd_groups_seen.push_back(group_key)
9556 Перебор — for(const std::string &group : subcmd_groups_seen)
9557   Операция — out << "\n" << group << ":\n"
9558   Объявляет — std::vector<const App *> subcommands_group = app->get_subcommands( [&group](const App *sub_app) { return detail::to_lower(sub_app->get_group()) == detail::to_lower(group); });
9560   Перебор — for(const App *new_com : subcommands_group)
9561     Если (new_com->get_name().empty())
9562       Переходит к следующей итерации — continue;
9563     Если (mode != AppFormatMode::All)
9564       Операция — out << make_subcommand(new_com)
9565     Иначе
9566       Операция — out << new_com->help(new_com->get_name(), AppFormatMode::Sub)
9567       Операция — out << "\n"
9572 Возвращает out.str()
```

<a id="sym-762103"></a>

## pxr_CLI::CLI::Formatter::make_subcommands::__anon06fa16e46402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9549 · function

```
pxr_CLI::CLI::Formatter::make_subcommands::__anon06fa16e46402(std::string a)
```

Лямбда AST · строки 9549–9551

```
9549 Захват лямбды — [&group_key]
9550 Возвращает detail::to_lower(a) == detail::to_lower(group_key)
```

<a id="sym-762104"></a>

## pxr_CLI::CLI::Formatter::make_subcommands::__anon06fa16e46502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9559 · function

```
pxr_CLI::CLI::Formatter::make_subcommands::__anon06fa16e46502(const App *sub_app)
```

Лямбда AST · строки 9559–9559

```
9559 Захват лямбды — [&group]
9559 Возвращает detail::to_lower(sub_app->get_group()) == detail::to_lower(group)
```

<a id="sym-762105"></a>

## pxr_CLI::CLI::Formatter::make_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9575 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_subcommand(const App * sub) const
```

Границы Ctags · строки 9575–9579

```
9576 Объявляет — std::stringstream out;
9577 Вызывает detail::format_help(out, sub->get_display_name(true), sub->get_description(), column_width_)
9578 Возвращает out.str()
```

<a id="sym-762106"></a>

## pxr_CLI::CLI::Formatter::make_expanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9581 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_expanded(const App * sub) const
```

Границы Ctags · строки 9581–9599

```
9582 Объявляет — std::stringstream out;
9583 Операция — out << sub->get_display_name(true) << "\n"
9585 Операция — out << make_description(sub)
9586 Если (sub->get_name().empty() && !sub->get_aliases().empty())
9587   Вызывает detail::format_aliases(out, sub->get_aliases(), column_width_ + 2)
9589 Операция — out << make_positionals(sub)
9590 Операция — out << make_groups(sub, AppFormatMode::Sub)
9591 Операция — out << make_subcommands(sub, AppFormatMode::Sub)
9594 Объявляет — std::string tmp = detail::find_and_replace(out.str(), "\n\n", "\n");
9595 Записывает в tmp значение tmp.substr(0, tmp.size() - 1)
9598 Возвращает detail::find_and_replace(tmp, "\n", "\n  ") + "\n"
```

<a id="sym-762107"></a>

## pxr_CLI::CLI::Formatter::make_option_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9601 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_option_name(const Option * opt,bool is_positional) const
```

Границы Ctags · строки 9601–9606

```
9602 Если (is_positional)
9603   Возвращает opt->get_name(true, false)
9605 Возвращает opt->get_name(false, true)
```

<a id="sym-762108"></a>

## pxr_CLI::CLI::Formatter::make_option_opts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9608 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_option_opts(const Option * opt) const
```

Границы Ctags · строки 9608–9641

```
9609 Объявляет — std::stringstream out;
9611 Если (!opt->get_option_text().empty())
9612   Операция — out << " " << opt->get_option_text()
9613 Иначе
9614   Если (opt->get_type_size() != 0)
9615     Если (!opt->get_type_name().empty())
9616       Операция — out << " " << get_label(opt->get_type_name())
9617     Если (!opt->get_default_str().empty())
9618       Операция — out << " [" << opt->get_default_str() << "] "
9619     Если (opt->get_expected_max() == detail::expected_max_vector_size)
9620       Операция — out << " ..."
9621     Иначе
9621       Если (opt->get_expected_min() > 1)
9622         Операция — out << " x " << opt->get_expected()
9624     Если (opt->get_required())
9625       Операция — out << " " << get_label("REQUIRED")
9627   Если (!opt->get_envname().empty())
9628     Операция — out << " (" << get_label("Env") << ":" << opt->get_envname() << ")"
9629   Если (!opt->get_needs().empty())
9630     Операция — out << " " << get_label("Needs") << ":"
9631     Перебор — for(const Option *op : opt->get_needs())
9632       Операция — out << " " << op->get_name()
9634   Если (!opt->get_excludes().empty())
9635     Операция — out << " " << get_label("Excludes") << ":"
9636     Перебор — for(const Option *op : opt->get_excludes())
9637       Операция — out << " " << op->get_name()
9640 Возвращает out.str()
```

<a id="sym-762109"></a>

## pxr_CLI::CLI::Formatter::make_option_desc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9643 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_option_desc(const Option * opt) const
```

Возвращает результат opt->get_description без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9643–9643

```
9643 Возвращает opt->get_description()
```

<a id="sym-762110"></a>

## pxr_CLI::CLI::Formatter::make_option_usage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 9645 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Formatter::make_option_usage(const Option * opt) const
```

Границы Ctags · строки 9645–9655

```
9647 Объявляет — std::stringstream out;
9648 Операция — out << make_option_name(opt, true)
9649 Если (opt->get_expected_max() >= detail::expected_max_vector_size)
9650   Операция — out << "..."
9651 Иначе
9651   Если (opt->get_expected_max() > 1)
9652     Операция — out << "(" << opt->get_expected() << "x)"
9654 Возвращает opt->get_required() ? out.str() : "[" + out.str() + "]"
```

<a id="sym-762111"></a>

## pxr_tsl::rh::power_of_two_growth_policy::power_of_two_growth_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 110 · function

```
pxr_tsl::rh::power_of_two_growth_policy::power_of_two_growth_policy(std::size_t & min_bucket_count_in_out)
```

AST · строки 110–123

```
111 Если (min_bucket_count_in_out > max_bucket_count())
112   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
116 Если (min_bucket_count_in_out > 0)
117   Записывает в min_bucket_count_in_out значение round_up_to_power_of_two(min_bucket_count_in_out)
119   Записывает в m_mask значение min_bucket_count_in_out - 1
120 Иначе
121   Записывает в m_mask значение 0
```

<a id="sym-762112"></a>

## pxr_tsl::rh::power_of_two_growth_policy::bucket_for_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 129 · function

```
std::size_t pxr_tsl::rh::power_of_two_growth_policy::bucket_for_hash(std::size_t hash) const
```

AST · строки 129–131

```
130 Возвращает hash & m_mask
```

<a id="sym-762113"></a>

## pxr_tsl::rh::power_of_two_growth_policy::next_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 136 · function

```
std::size_t pxr_tsl::rh::power_of_two_growth_policy::next_bucket_count() const
```

AST · строки 136–143

```
137 Если ((m_mask + 1) > max_bucket_count() / GrowthFactor)
138   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
142 Возвращает (m_mask + 1) * GrowthFactor
```

<a id="sym-762114"></a>

## pxr_tsl::rh::power_of_two_growth_policy::max_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 148 · function

```
std::size_t pxr_tsl::rh::power_of_two_growth_policy::max_bucket_count() const
```

AST · строки 148–151

```
150 Возвращает (std::numeric_limits<std::size_t>::max() / 2) + 1
```

<a id="sym-762115"></a>

## pxr_tsl::rh::power_of_two_growth_policy::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 158 · function

```
void pxr_tsl::rh::power_of_two_growth_policy::clear()
```

Выполняет присваивание m_mask из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в m_mask значение 0
```

<a id="sym-762116"></a>

## pxr_tsl::rh::power_of_two_growth_policy::round_up_to_power_of_two

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 161 · function

```
std::size_t pxr_tsl::rh::power_of_two_growth_policy::round_up_to_power_of_two(std::size_t value)
```

AST · строки 161–176

```
162 Если (is_power_of_two(value))
163   Возвращает value
166 Если (value == 0)
167   Возвращает 1
170 Операция — --value
171 Цикл — for (std::size_t i = 1; i < sizeof(std::size_t) * CHAR_BIT; i *= 2)
172   Обновляет value операцией |= с value >> i
175 Возвращает value + 1
```

<a id="sym-762117"></a>

## pxr_tsl::rh::power_of_two_growth_policy::is_power_of_two

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 178 · function

```
bool pxr_tsl::rh::power_of_two_growth_policy::is_power_of_two(std::size_t value)
```

AST · строки 178–180

```
179 Возвращает value != 0 && (value & (value - 1)) == 0
```

<a id="sym-762118"></a>

## pxr_tsl::rh::power_of_two_growth_policy::is_power_of_two

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 183 · prototype

```
static_assert (&& GrowthFactor>=2,"GrowthFactor must be a power of two >= 2.") pxr_tsl::rh::power_of_two_growth_policy::is_power_of_two(GrowthFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-762119"></a>

## pxr_tsl::rh::mod_growth_policy::mod_growth_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 197 · function

```
pxr_tsl::rh::mod_growth_policy::mod_growth_policy(std::size_t & min_bucket_count_in_out)
```

AST · строки 197–208

```
198 Если (min_bucket_count_in_out > max_bucket_count())
199   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
203 Если (min_bucket_count_in_out > 0)
204   Записывает в m_mod значение min_bucket_count_in_out
205 Иначе
206   Записывает в m_mod значение 1
```

<a id="sym-762120"></a>

## pxr_tsl::rh::mod_growth_policy::bucket_for_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 210 · function

```
std::size_t pxr_tsl::rh::mod_growth_policy::bucket_for_hash(std::size_t hash) const
```

AST · строки 210–212

```
211 Возвращает hash % m_mod
```

<a id="sym-762121"></a>

## pxr_tsl::rh::mod_growth_policy::next_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 214 · function

```
std::size_t pxr_tsl::rh::mod_growth_policy::next_bucket_count() const
```

AST · строки 214–232

```
215 Если (m_mod == max_bucket_count())
216   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
220 Объявляет — const double next_bucket_count = std::ceil(double(m_mod) * REHASH_SIZE_MULTIPLICATION_FACTOR);
222 Если (!std::isnormal(next_bucket_count))
223   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
227 Если (next_bucket_count > double(max_bucket_count()))
228   Возвращает max_bucket_count()
229 Иначе
230   Возвращает std::size_t(next_bucket_count)
```

<a id="sym-762122"></a>

## pxr_tsl::rh::mod_growth_policy::max_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 234 · function

```
std::size_t pxr_tsl::rh::mod_growth_policy::max_bucket_count() const
```

AST · строки 234–234

```
234 Возвращает MAX_BUCKET_COUNT
```

<a id="sym-762123"></a>

## pxr_tsl::rh::mod_growth_policy::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 236 · function

```
void pxr_tsl::rh::mod_growth_policy::clear()
```

Выполняет присваивание m_mod из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–236

```
236 Записывает в m_mod значение 1
```

<a id="sym-762124"></a>

## pxr_tsl::rh::detail::mod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 320 · function

```
std::size_t pxr_tsl::rh::detail::mod(std::size_t hash)
```

AST · строки 320–322

```
321 Возвращает hash % PRIMES[IPrime]
```

<a id="sym-762125"></a>

## pxr_tsl::rh::prime_growth_policy::prime_growth_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 376 · function

```
pxr_tsl::rh::prime_growth_policy::prime_growth_policy(std::size_t & min_bucket_count_in_out)
```

AST · строки 376–391

```
377 Объявляет — auto it_prime = std::lower_bound( detail::PRIMES.begin(), detail::PRIMES.end(), min_bucket_count_in_out);
379 Если (it_prime == detail::PRIMES.end())
380   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
384 Записывает в m_iprime значение static_cast<unsigned int>( std::distance(detail::PRIMES.begin(), it_prime))
386 Если (min_bucket_count_in_out > 0)
387   Записывает в min_bucket_count_in_out значение *it_prime
388 Иначе
389   Записывает в min_bucket_count_in_out значение 0
```

<a id="sym-762126"></a>

## pxr_tsl::rh::prime_growth_policy::bucket_for_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 393 · function

```
std::size_t pxr_tsl::rh::prime_growth_policy::bucket_for_hash(std::size_t hash) const
```

AST · строки 393–395

```
394 Возвращает detail::MOD_PRIME[m_iprime](hash)
```

<a id="sym-762127"></a>

## pxr_tsl::rh::prime_growth_policy::next_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 397 · function

```
std::size_t pxr_tsl::rh::prime_growth_policy::next_bucket_count() const
```

AST · строки 397–404

```
398 Если (m_iprime + 1 >= detail::PRIMES.size())
399   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The hash table exceeds its maximum size.")
403 Возвращает detail::PRIMES[m_iprime + 1]
```

<a id="sym-762128"></a>

## pxr_tsl::rh::prime_growth_policy::max_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 406 · function

```
std::size_t pxr_tsl::rh::prime_growth_policy::max_bucket_count() const
```

Возвращает результат detail::PRIMES.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает detail::PRIMES.back()
```

<a id="sym-762129"></a>

## pxr_tsl::rh::prime_growth_policy::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_growth_policy.h, строка 408 · function

```
void pxr_tsl::rh::prime_growth_policy::clear()
```

Выполняет присваивание m_iprime из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–408

```
408 Записывает в m_iprime значение 0
```

<a id="sym-762130"></a>

## pxr_tsl::detail_robin_hash::clamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 76 · function

```
const T & pxr_tsl::detail_robin_hash::clamp(const T & v,const T & lo,const T & hi)
```

Границы Ctags · строки 76–78

```
77 Возвращает std::min(hi, std::max(lo, v))
```

<a id="sym-762131"></a>

## pxr_tsl::detail_robin_hash::numeric_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 81 · function

```
T pxr_tsl::detail_robin_hash::numeric_cast(U value,const char * error_message="numeric_cast() failed.")
```

AST · строки 81–98

```
83 Объявляет — T ret = static_cast<T>(value);
84 Если (static_cast<U>(ret) != value)
85   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::runtime_error, error_message)
88 Объявляет — const bool is_same_signedness = (std::is_unsigned<T>::value && std::is_unsigned<U>::value) || (std::is_signed<T>::value && std::is_signed<U>::value);
91 Если (!is_same_signedness && (ret < T{}) != (value < U{}))
92   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::runtime_error, error_message)
95 Вызывает PXR_TSL_RH_UNUSED(error_message)
97 Возвращает ret
```

<a id="sym-762132"></a>

## pxr_tsl::detail_robin_hash::deserialize_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 101 · function

```
T pxr_tsl::detail_robin_hash::deserialize_value(Deserializer & deserializer)
```

AST · строки 101–109

```
104 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1910
105   Возвращает deserializer.Deserializer::operator()<T>()
106   Ветка препроцессора — #else
107     Возвращает deserializer.Deserializer::template operator()<T>()
```

<a id="sym-762133"></a>

## pxr_tsl::detail_robin_hash::bucket_entry_hash::bucket_hash_equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 130 · function

```
bool pxr_tsl::detail_robin_hash::bucket_entry_hash::bucket_hash_equal(std::size_t) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-762134"></a>

## pxr_tsl::detail_robin_hash::bucket_entry_hash::truncated_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 132 · function

```
truncated_hash_type pxr_tsl::detail_robin_hash::bucket_entry_hash::truncated_hash() const
```

AST · строки 132–132

```
132 Возвращает 0
```

<a id="sym-762135"></a>

## pxr_tsl::detail_robin_hash::bucket_entry_hash::set_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 135 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry_hash::set_hash(truncated_hash_type)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-762136"></a>

## pxr_tsl::detail_robin_hash::bucket_entry_hash::bucket_hash_equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 141 · function

```
bool pxr_tsl::detail_robin_hash::bucket_entry_hash::bucket_hash_equal(std::size_t hash) const
```

AST · строки 141–143

```
142 Возвращает m_hash == truncated_hash_type(hash)
```

<a id="sym-762137"></a>

## pxr_tsl::detail_robin_hash::bucket_entry_hash::truncated_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 145 · function

```
truncated_hash_type pxr_tsl::detail_robin_hash::bucket_entry_hash::truncated_hash() const
```

AST · строки 145–145

```
145 Возвращает m_hash
```

<a id="sym-762138"></a>

## pxr_tsl::detail_robin_hash::bucket_entry_hash::set_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 148 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry_hash::set_hash(truncated_hash_type hash)
```

AST · строки 148–150

```
149 Записывает в m_hash значение truncated_hash_type(hash)
```

<a id="sym-762139"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 182 · function

```
pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry()
```

AST · строки 182–187

```
183 Инициализирует — : bucket_hash(), m_dist_from_ideal_bucket(EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET), m_last_bucket(false)
186 Вызывает pxr_tsl_rh_assert(empty())
```

<a id="sym-762140"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 189 · function

```
pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry(bool last_bucket)
```

AST · строки 189–194

```
190 Инициализирует — : bucket_hash(), m_dist_from_ideal_bucket(EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET), m_last_bucket(last_bucket)
193 Вызывает pxr_tsl_rh_assert(empty())
```

<a id="sym-762141"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 196 · function

```
pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry(const bucket_entry & other)
```

AST · строки 196–207

```
198 Инициализирует — : bucket_hash(other), m_dist_from_ideal_bucket(EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET), m_last_bucket(other.m_last_bucket)
201 Если (!other.empty())
202   Операция — ::new (static_cast<void*>(std::addressof(m_value))) value_type(other.value())
204   Записывает в m_dist_from_ideal_bucket значение other.m_dist_from_ideal_bucket
206 Вызывает pxr_tsl_rh_assert(empty() == other.empty())
```

<a id="sym-762142"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 214 · function

```
pxr_tsl::detail_robin_hash::bucket_entry::bucket_entry(bucket_entry && other)
```

AST · строки 214–225

```
216 Инициализирует — : bucket_hash(std::move(other)), m_dist_from_ideal_bucket(EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET), m_last_bucket(other.m_last_bucket)
219 Если (!other.empty())
220   Операция — ::new (static_cast<void*>(std::addressof(m_value))) value_type(std::move(other.value()))
222   Записывает в m_dist_from_ideal_bucket значение other.m_dist_from_ideal_bucket
224 Вызывает pxr_tsl_rh_assert(empty() == other.empty())
```

<a id="sym-762143"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 227 · function

```
bucket_entry & pxr_tsl::detail_robin_hash::bucket_entry::operator =(const bucket_entry & other)
```

Границы Ctags · строки 227–243

```
229 Если (this != &other)
230   Вызывает clear()
232   Вызывает bucket_hash::operator=(other)
233   Если (!other.empty())
234     Операция — ::new (static_cast<void*>(std::addressof(m_value))) value_type(other.value())
238   Записывает в m_dist_from_ideal_bucket значение other.m_dist_from_ideal_bucket
239   Записывает в m_last_bucket значение other.m_last_bucket
242 Возвращает *this
```

<a id="sym-762144"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 245 · prototype

```
bucket_entry & pxr_tsl::detail_robin_hash::bucket_entry::operator =(bucket_entry &&)
```

Явное объявление · строки 245–245

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762145"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::~bucket_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 247 · function

```
pxr_tsl::detail_robin_hash::bucket_entry::~bucket_entry()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–247

```
247 Вызывает clear()
```

<a id="sym-762146"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 249 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry::clear()
```

AST · строки 249–254

```
250 Если (!empty())
251   Вызывает destroy_value()
252   Записывает в m_dist_from_ideal_bucket значение EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET
```

<a id="sym-762147"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 256 · function

```
bool pxr_tsl::detail_robin_hash::bucket_entry::empty() const
```

Результат определяет оператор == для левого операнда m_dist_from_ideal_bucket и правого операнда EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET.

AST · строки 256–258

```
257 Возвращает m_dist_from_ideal_bucket == EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET
```

<a id="sym-762148"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 260 · function

```
value_type & pxr_tsl::detail_robin_hash::bucket_entry::value()
```

Границы Ctags · строки 260–268

```
261 Вызывает pxr_tsl_rh_assert(!empty())
262 Ветка препроцессора — #if defined(__cplusplus) && __cplusplus >= 201703L
263   Возвращает *std::launder( reinterpret_cast<value_type*>(std::addressof(m_value)))
265   Ветка препроцессора — #else
266     Возвращает *reinterpret_cast<value_type*>(std::addressof(m_value))
```

<a id="sym-762149"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 270 · function

```
const value_type & pxr_tsl::detail_robin_hash::bucket_entry::value() const
```

Границы Ctags · строки 270–278

```
271 Вызывает pxr_tsl_rh_assert(!empty())
272 Ветка препроцессора — #if defined(__cplusplus) && __cplusplus >= 201703L
273   Возвращает *std::launder( reinterpret_cast<const value_type*>(std::addressof(m_value)))
275   Ветка препроцессора — #else
276     Возвращает *reinterpret_cast<const value_type*>(std::addressof(m_value))
```

<a id="sym-762150"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::dist_from_ideal_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 280 · function

```
distance_type pxr_tsl::detail_robin_hash::bucket_entry::dist_from_ideal_bucket() const
```

AST · строки 280–282

```
281 Возвращает m_dist_from_ideal_bucket
```

<a id="sym-762151"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::last_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 284 · function

```
bool pxr_tsl::detail_robin_hash::bucket_entry::last_bucket() const
```

AST · строки 284–284

```
284 Возвращает m_last_bucket
```

<a id="sym-762152"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::set_as_last_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 286 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry::set_as_last_bucket()
```

Выполняет присваивание m_last_bucket из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–286

```
286 Записывает в m_last_bucket значение true
```

<a id="sym-762153"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::set_value_of_empty_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 289 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry::set_value_of_empty_bucket(distance_type dist_from_ideal_bucket,truncated_hash_type hash,Args &&...value_type_args)
```

AST · строки 289–301

```
292 Вызывает pxr_tsl_rh_assert(dist_from_ideal_bucket >= 0)
293 Вызывает pxr_tsl_rh_assert(empty())
295 Операция — ::new (static_cast<void*>(std::addressof(m_value))) value_type(std::forward<Args>(value_type_args)...)
297 Вызывает this->set_hash(hash)
298 Записывает в m_dist_from_ideal_bucket значение dist_from_ideal_bucket
300 Вызывает pxr_tsl_rh_assert(!empty())
```

<a id="sym-762154"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::swap_with_value_in_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 303 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry::swap_with_value_in_bucket(distance_type & dist_from_ideal_bucket,truncated_hash_type & hash,value_type & value)
```

AST · строки 303–320

```
305 Вызывает pxr_tsl_rh_assert(!empty())
306 Вызывает pxr_tsl_rh_assert(dist_from_ideal_bucket > m_dist_from_ideal_bucket)
308 Объявляет — using std::swap;
309 Вызывает swap(value, this->value())
310 Вызывает swap(dist_from_ideal_bucket, m_dist_from_ideal_bucket)
312 Если (StoreHash)
313   Объявляет — const truncated_hash_type tmp_hash = this->truncated_hash();
314   Вызывает this->set_hash(hash)
315   Записывает в hash значение tmp_hash
316 Иначе
318   Вызывает PXR_TSL_RH_UNUSED(hash)
```

<a id="sym-762155"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::truncate_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 322 · function

```
truncated_hash_type pxr_tsl::detail_robin_hash::bucket_entry::truncate_hash(std::size_t hash)
```

Возвращает результат truncated_hash_type с аргументами hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–324

```
323 Возвращает truncated_hash_type(hash)
```

<a id="sym-762156"></a>

## pxr_tsl::detail_robin_hash::bucket_entry::destroy_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 327 · function

```
void pxr_tsl::detail_robin_hash::bucket_entry::destroy_value()
```

AST · строки 327–330

```
328 Вызывает pxr_tsl_rh_assert(!empty())
329 Вызывает value().~value_type()
```

<a id="sym-762157"></a>

## pxr_tsl::detail_robin_hash::robin_hash::USE_STORED_HASH_ON_REHASH

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 426 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::USE_STORED_HASH_ON_REHASH(size_type bucket_count)
```

AST · строки 426–438

```
427 Если (STORE_HASH && sizeof(std::size_t) == sizeof(truncated_hash_type))
428   Вызывает PXR_TSL_RH_UNUSED(bucket_count)
429   Возвращает true
430 Иначе
430   Если (STORE_HASH && is_power_of_two_policy<GrowthPolicy>::value)
431     Возвращает bucket_count == 0 || (bucket_count - 1) <= std::numeric_limits<truncated_hash_type>::max()
434   Иначе
435     Вызывает PXR_TSL_RH_UNUSED(bucket_count)
436     Возвращает false
```

<a id="sym-762158"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 469 · function

```
pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator(bucket_entry_ptr bucket)
```

AST · строки 469–469

```
469 Инициализирует — : m_bucket(bucket)
469 Пустое тело функции.
```

<a id="sym-762159"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 478 · function

```
pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator()
```

AST · строки 478–478

```
478 Пустое тело функции.
```

<a id="sym-762160"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 483 · function

```
pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator(const robin_iterator<!TIsConst> & other)
```

AST · строки 483–484

```
484 Инициализирует — : m_bucket(other.m_bucket)
484 Пустое тело функции.
```

<a id="sym-762161"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 486 · prototype

```
pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator(const robin_iterator & other)
```

Явное объявление · строки 486–486

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-762162"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 487 · prototype

```
pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::robin_iterator(robin_iterator && other)
```

Явное объявление · строки 487–487

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-762163"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 488 · prototype

```
robin_iterator & pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator =(const robin_iterator & other)
```

Явное объявление · строки 488–488

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-762164"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 489 · prototype

```
robin_iterator & pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator =(robin_iterator && other)
```

Явное объявление · строки 489–489

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-762165"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 491 · function

```
const typename robin_hash::key_type & pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::key() const
```

Границы Ctags · строки 491–493

```
492 Возвращает KeySelect()(m_bucket->value())
```

<a id="sym-762166"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 498 · function

```
const typename U::value_type & pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::value() const
```

Границы Ctags · строки 498–500

```
499 Возвращает U()(m_bucket->value())
```

<a id="sym-762167"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 505 · function

```
U::value_type & pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::value() const
```

Границы Ctags · строки 505–507

```
506 Возвращает U()(m_bucket->value())
```

<a id="sym-762168"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 509 · function

```
reference pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator *() const
```

Возвращает результат m_bucket->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–509

```
509 Возвращает m_bucket->value()
```

<a id="sym-762169"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 511 · function

```
pointer pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator ->() const
```

AST · строки 511–511

```
511 Возвращает std::addressof(m_bucket->value())
```

<a id="sym-762170"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 513 · function

```
robin_iterator & pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator ++()
```

Границы Ctags · строки 513–525

```
514 Цикл с условием — while (true)
515   Если (m_bucket->last_bucket())
516     Операция — ++m_bucket
517     Возвращает *this
520   Операция — ++m_bucket
521   Если (!m_bucket->empty())
522     Возвращает *this
```

<a id="sym-762171"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 527 · function

```
robin_iterator pxr_tsl::detail_robin_hash::robin_hash::robin_iterator::operator ++(int)
```

AST · строки 527–532

```
528 Объявляет — robin_iterator tmp(*this);
529 Операция — ++*this
531 Возвращает tmp
```

<a id="sym-762172"></a>

## pxr_tsl::detail_robin_hash::robin_hash::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 534 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::operator ==(const robin_iterator & lhs,const robin_iterator & rhs)
```

Результат определяет оператор == для левого операнда lhs.m_bucket и правого операнда rhs.m_bucket.

AST · строки 534–537

```
536 Возвращает lhs.m_bucket == rhs.m_bucket
```

<a id="sym-762173"></a>

## pxr_tsl::detail_robin_hash::robin_hash::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 539 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::operator !=(const robin_iterator & lhs,const robin_iterator & rhs)
```

AST · строки 539–542

```
541 Возвращает !(lhs == rhs)
```

<a id="sym-762174"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 550 · function

```
pxr_tsl::detail_robin_hash::robin_hash::robin_hash(size_type bucket_count,const Hash & hash,const KeyEqual & equal,const Allocator & alloc,float min_load_factor=DEFAULT_MIN_LOAD_FACTOR,float max_load_factor=DEFAULT_MAX_LOAD_FACTOR)
```

AST · строки 550–576

```
554 Инициализирует — : Hash(hash), KeyEqual(equal), GrowthPolicy(bucket_count), m_buckets_data(bucket_count, alloc), m_buckets(m_buckets_data.empty() ? static_empty_bucket_ptr() : m_buckets_data.data()), m_bucket_count(bucket_count), m_nb_elements(0), m_grow_on_next_insert(false), m_try_shrink_on_next_insert(false)
564 Если (bucket_count > max_bucket_count())
565   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::length_error, "The map exceeds its maximum bucket count.")
569 Если (m_bucket_count > 0)
570   Вызывает pxr_tsl_rh_assert(!m_buckets_data.empty())
571   Вызывает m_buckets_data.back().set_as_last_bucket()
574 Вызывает this->min_load_factor(min_load_factor)
575 Вызывает this->max_load_factor(max_load_factor)
```

<a id="sym-762175"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 619 · function

```
pxr_tsl::detail_robin_hash::robin_hash::robin_hash(const robin_hash & other)
```

AST · строки 619–632

```
620 Инициализирует — : Hash(other), KeyEqual(other), GrowthPolicy(other), m_buckets_data(other.m_buckets_data), m_buckets(m_buckets_data.empty() ? static_empty_bucket_ptr() : m_buckets_data.data()), m_bucket_count(other.m_bucket_count), m_nb_elements(other.m_nb_elements), m_load_threshold(other.m_load_threshold), m_min_load_factor(other.m_min_load_factor), m_max_load_factor(other.m_max_load_factor), m_grow_on_next_insert(other.m_grow_on_next_insert), m_try_shrink_on_next_insert(other.m_try_shrink_on_next_insert)
632 Пустое тело функции.
```

<a id="sym-762176"></a>

## pxr_tsl::detail_robin_hash::robin_hash::robin_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 634 · function

```
pxr_tsl::detail_robin_hash::robin_hash::robin_hash(robin_hash && other)
```

AST · строки 634–653

```
639 Инициализирует — : Hash(std::move(static_cast<Hash&>(other))), KeyEqual(std::move(static_cast<KeyEqual&>(other))), GrowthPolicy(std::move(static_cast<GrowthPolicy&>(other))), m_buckets_data(std::move(other.m_buckets_data)), m_buckets(m_buckets_data.empty() ? static_empty_bucket_ptr() : m_buckets_data.data()), m_bucket_count(other.m_bucket_count), m_nb_elements(other.m_nb_elements), m_load_threshold(other.m_load_threshold), m_min_load_factor(other.m_min_load_factor), m_max_load_factor(other.m_max_load_factor), m_grow_on_next_insert(other.m_grow_on_next_insert), m_try_shrink_on_next_insert(other.m_try_shrink_on_next_insert)
652 Вызывает other.clear_and_shrink()
```

<a id="sym-762177"></a>

## pxr_tsl::detail_robin_hash::robin_hash::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 655 · function

```
robin_hash & pxr_tsl::detail_robin_hash::robin_hash::operator =(const robin_hash & other)
```

Границы Ctags · строки 655–676

```
656 Если (&other != this)
657   Вызывает Hash::operator=(other)
658   Вызывает KeyEqual::operator=(other)
659   Вызывает GrowthPolicy::operator=(other)
661   Записывает в m_buckets_data значение other.m_buckets_data
662   Записывает в m_buckets значение m_buckets_data.empty() ? static_empty_bucket_ptr() : m_buckets_data.data()
664   Записывает в m_bucket_count значение other.m_bucket_count
665   Записывает в m_nb_elements значение other.m_nb_elements
667   Записывает в m_load_threshold значение other.m_load_threshold
668   Записывает в m_min_load_factor значение other.m_min_load_factor
669   Записывает в m_max_load_factor значение other.m_max_load_factor
671   Записывает в m_grow_on_next_insert значение other.m_grow_on_next_insert
672   Записывает в m_try_shrink_on_next_insert значение other.m_try_shrink_on_next_insert
675 Возвращает *this
```

<a id="sym-762178"></a>

## pxr_tsl::detail_robin_hash::robin_hash::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 678 · function

```
robin_hash & pxr_tsl::detail_robin_hash::robin_hash::operator =(robin_hash && other)
```

Границы Ctags · строки 678–683

```
679 Вызывает other.swap(*this)
680 Вызывает other.clear_and_shrink()
682 Возвращает *this
```

<a id="sym-762179"></a>

## pxr_tsl::detail_robin_hash::robin_hash::get_allocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 685 · function

```
allocator_type pxr_tsl::detail_robin_hash::robin_hash::get_allocator() const
```

Возвращает результат m_buckets_data.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–687

```
686 Возвращает m_buckets_data.get_allocator()
```

<a id="sym-762180"></a>

## pxr_tsl::detail_robin_hash::robin_hash::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 692 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::begin()
```

AST · строки 692–699

```
693 Объявляет — std::size_t i = 0;
694 Цикл с условием — while (i < m_bucket_count && m_buckets[i].empty())
695   Операция — i++
698 Возвращает iterator(m_buckets + i)
```

<a id="sym-762181"></a>

## pxr_tsl::detail_robin_hash::robin_hash::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 701 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–701

```
701 Возвращает cbegin()
```

<a id="sym-762182"></a>

## pxr_tsl::detail_robin_hash::robin_hash::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 703 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::cbegin() const
```

AST · строки 703–710

```
704 Объявляет — std::size_t i = 0;
705 Цикл с условием — while (i < m_bucket_count && m_buckets[i].empty())
706   Операция — i++
709 Возвращает const_iterator(m_buckets + i)
```

<a id="sym-762183"></a>

## pxr_tsl::detail_robin_hash::robin_hash::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 712 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::end()
```

Возвращает результат iterator с аргументами m_buckets + m_bucket_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–712

```
712 Возвращает iterator(m_buckets + m_bucket_count)
```

<a id="sym-762184"></a>

## pxr_tsl::detail_robin_hash::robin_hash::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 714 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–714

```
714 Возвращает cend()
```

<a id="sym-762185"></a>

## pxr_tsl::detail_robin_hash::robin_hash::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 716 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::cend() const
```

Возвращает результат const_iterator с аргументами m_buckets + m_bucket_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–718

```
717 Возвращает const_iterator(m_buckets + m_bucket_count)
```

<a id="sym-762186"></a>

## pxr_tsl::detail_robin_hash::robin_hash::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 723 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::empty() const
```

Результат определяет оператор == для левого операнда m_nb_elements и правого операнда 0.

AST · строки 723–723

```
723 Возвращает m_nb_elements == 0
```

<a id="sym-762187"></a>

## pxr_tsl::detail_robin_hash::robin_hash::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 725 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::size() const
```

AST · строки 725–725

```
725 Возвращает m_nb_elements
```

<a id="sym-762188"></a>

## pxr_tsl::detail_robin_hash::robin_hash::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 727 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::max_size() const
```

Возвращает результат m_buckets_data.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает m_buckets_data.max_size()
```

<a id="sym-762189"></a>

## pxr_tsl::detail_robin_hash::robin_hash::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 732 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::clear()
```

AST · строки 732–743

```
733 Если (m_min_load_factor > 0.0f)
734   Вызывает clear_and_shrink()
735 Иначе
736   Перебор — for (auto& bucket : m_buckets_data)
737     Вызывает bucket.clear()
740   Записывает в m_nb_elements значение 0
741   Записывает в m_grow_on_next_insert значение false
```

<a id="sym-762190"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 746 · function

```
std::pair<iterator,bool> pxr_tsl::detail_robin_hash::robin_hash::insert(P && value)
```

AST · строки 746–748

```
747 Возвращает insert_impl(KeySelect()(value), std::forward<P>(value))
```

<a id="sym-762191"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_hint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 751 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::insert_hint(const_iterator hint,P && value)
```

AST · строки 751–758

```
752 Если (hint != cend() && compare_keys(KeySelect()(*hint), KeySelect()(value)))
754   Возвращает mutable_iterator(hint)
757 Возвращает insert(std::forward<P>(value)).first
```

<a id="sym-762192"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 761 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::insert(InputIt first,InputIt last)
```

AST · строки 761–778

```
762 Если (std::is_base_of< std::forward_iterator_tag, typename std::iterator_traits<InputIt>::iterator_category>::value)
765   Объявляет — const auto nb_elements_insert = std::distance(first, last);
766   Объявляет — const size_type nb_free_buckets = m_load_threshold - size();
767   Вызывает pxr_tsl_rh_assert(m_load_threshold >= size())
769   Если (nb_elements_insert > 0 && nb_free_buckets < size_type(nb_elements_insert))
771     Вызывает reserve(size() + size_type(nb_elements_insert))
775 Цикл — for (; first != last; ++first)
776   Вызывает insert(*first)
```

<a id="sym-762193"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_or_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 781 · function

```
std::pair<iterator,bool> pxr_tsl::detail_robin_hash::robin_hash::insert_or_assign(K && key,M && obj)
```

AST · строки 781–788

```
782 Объявляет — auto it = try_emplace(std::forward<K>(key), std::forward<M>(obj));
783 Если (!it.second)
784   Записывает в it.first.value() значение std::forward<M>(obj)
787 Возвращает it
```

<a id="sym-762194"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_or_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 791 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::insert_or_assign(const_iterator hint,K && key,M && obj)
```

AST · строки 791–800

```
792 Если (hint != cend() && compare_keys(KeySelect()(*hint), key))
793   Объявляет — auto it = mutable_iterator(hint);
794   Записывает в it.value() значение std::forward<M>(obj)
796   Возвращает it
799 Возвращает insert_or_assign(std::forward<K>(key), std::forward<M>(obj)).first
```

<a id="sym-762195"></a>

## pxr_tsl::detail_robin_hash::robin_hash::emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 803 · function

```
std::pair<iterator,bool> pxr_tsl::detail_robin_hash::robin_hash::emplace(Args &&...args)
```

AST · строки 803–805

```
804 Возвращает insert(value_type(std::forward<Args>(args)...))
```

<a id="sym-762196"></a>

## pxr_tsl::detail_robin_hash::robin_hash::emplace_hint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 808 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 808–810

```
809 Возвращает insert_hint(hint, value_type(std::forward<Args>(args)...))
```

<a id="sym-762197"></a>

## pxr_tsl::detail_robin_hash::robin_hash::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 813 · function

```
std::pair<iterator,bool> pxr_tsl::detail_robin_hash::robin_hash::try_emplace(K && key,Args &&...args)
```

AST · строки 813–817

```
814 Возвращает insert_impl(key, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(key)), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-762198"></a>

## pxr_tsl::detail_robin_hash::robin_hash::try_emplace_hint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 820 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::try_emplace_hint(const_iterator hint,K && key,Args &&...args)
```

AST · строки 820–826

```
821 Если (hint != cend() && compare_keys(KeySelect()(*hint), key))
822   Возвращает mutable_iterator(hint)
825 Возвращает try_emplace(std::forward<K>(key), std::forward<Args>(args)...).first
```

<a id="sym-762199"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase_fast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 828 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::erase_fast(iterator pos)
```

Передаёт управление erase_from_bucket с аргументами pos. Сам вызов записан как отдельная инструкция.

AST · строки 828–830

```
829 Вызывает erase_from_bucket(pos)
```

<a id="sym-762200"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 836 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::erase(iterator pos)
```

AST · строки 836–849

```
837 Вызывает erase_from_bucket(pos)
844 Если (pos.m_bucket->empty())
845   Операция — ++pos
848 Возвращает pos
```

<a id="sym-762201"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 851 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::erase(const_iterator pos)
```

AST · строки 851–851

```
851 Возвращает erase(mutable_iterator(pos))
```

<a id="sym-762202"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 853 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::erase(const_iterator first,const_iterator last)
```

AST · строки 853–914

```
854 Если (first == last)
855   Возвращает mutable_iterator(first)
858 Объявляет — auto first_mutable = mutable_iterator(first);
859 Объявляет — auto last_mutable = mutable_iterator(last);
860 Цикл — for (auto it = first_mutable.m_bucket; it != last_mutable.m_bucket; ++it)
861   Если (!it->empty())
862     Вызывает it->clear()
863     Операция — m_nb_elements--
867 Если (last_mutable == end())
868   Записывает в m_try_shrink_on_next_insert значение true
869   Возвращает end()
876 Объявляет — std::size_t icloser_bucket = static_cast<std::size_t>(first_mutable.m_bucket - m_buckets);
878 Объявляет — std::size_t ito_move_closer_value = static_cast<std::size_t>(last_mutable.m_bucket - m_buckets);
880 Вызывает pxr_tsl_rh_assert(ito_move_closer_value > icloser_bucket)
882 Объявляет — const std::size_t ireturn_bucket = ito_move_closer_value - std::min( ito_move_closer_value - icloser_bucket, std::size_t( m_buckets[ito_move_closer_value].dist_from_ideal_bucket()));
889 Цикл с условием — while (ito_move_closer_value < m_bucket_count && m_buckets[ito_move_closer_value].dist_from_ideal_bucket() > 0)
891   Записывает в icloser_bucket значение ito_move_closer_value - std::min( ito_move_closer_value - icloser_bucket, std::size_t( m_buckets[ito_move_closer_value].dist_from_ideal_bucket()))
898   Вызывает pxr_tsl_rh_assert(m_buckets[icloser_bucket].empty())
899   Объявляет — const distance_type new_distance = distance_type( m_buckets[ito_move_closer_value].dist_from_ideal_bucket() - (ito_move_closer_value - icloser_bucket));
902   Вызывает m_buckets[icloser_bucket].set_value_of_empty_bucket( new_distance, m_buckets[ito_move_closer_value].truncated_hash(), std::move(m_buckets[ito_move_closer_value].value()))
905   Вызывает m_buckets[ito_move_closer_value].clear()
907   Операция — ++icloser_bucket
908   Операция — ++ito_move_closer_value
911 Записывает в m_try_shrink_on_next_insert значение true
913 Возвращает iterator(m_buckets + ireturn_bucket)
```

<a id="sym-762203"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 917 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::erase(const K & key)
```

AST · строки 917–919

```
918 Возвращает erase(key, hash_key(key))
```

<a id="sym-762204"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 922 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::erase(const K & key,std::size_t hash)
```

AST · строки 922–930

```
923 Объявляет — auto it = find(key, hash);
924 Если (it != end())
925   Вызывает erase_from_bucket(it)
926   Возвращает 1
927 Иначе
928   Возвращает 0
```

<a id="sym-762205"></a>

## pxr_tsl::detail_robin_hash::robin_hash::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 932 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::swap(robin_hash & other)
```

AST · строки 932–947

```
933 Объявляет — using std::swap;
935 Вызывает swap(static_cast<Hash&>(*this), static_cast<Hash&>(other))
936 Вызывает swap(static_cast<KeyEqual&>(*this), static_cast<KeyEqual&>(other))
937 Вызывает swap(static_cast<GrowthPolicy&>(*this), static_cast<GrowthPolicy&>(other))
938 Вызывает swap(m_buckets_data, other.m_buckets_data)
939 Вызывает swap(m_buckets, other.m_buckets)
940 Вызывает swap(m_bucket_count, other.m_bucket_count)
941 Вызывает swap(m_nb_elements, other.m_nb_elements)
942 Вызывает swap(m_load_threshold, other.m_load_threshold)
943 Вызывает swap(m_min_load_factor, other.m_min_load_factor)
944 Вызывает swap(m_max_load_factor, other.m_max_load_factor)
945 Вызывает swap(m_grow_on_next_insert, other.m_grow_on_next_insert)
946 Вызывает swap(m_try_shrink_on_next_insert, other.m_try_shrink_on_next_insert)
```

<a id="sym-762206"></a>

## pxr_tsl::detail_robin_hash::robin_hash::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 954 · function

```
U::value_type & pxr_tsl::detail_robin_hash::robin_hash::at(const K & key)
```

Границы Ctags · строки 954–956

```
955 Возвращает at(key, hash_key(key))
```

<a id="sym-762207"></a>

## pxr_tsl::detail_robin_hash::robin_hash::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 960 · function

```
U::value_type & pxr_tsl::detail_robin_hash::robin_hash::at(const K & key,std::size_t hash)
```

Границы Ctags · строки 960–963

```
961 Возвращает const_cast<typename U::value_type&>( static_cast<const robin_hash*>(this)->at(key, hash))
```

<a id="sym-762208"></a>

## pxr_tsl::detail_robin_hash::robin_hash::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 967 · function

```
const typename U::value_type & pxr_tsl::detail_robin_hash::robin_hash::at(const K & key) const
```

Границы Ctags · строки 967–969

```
968 Возвращает at(key, hash_key(key))
```

<a id="sym-762209"></a>

## pxr_tsl::detail_robin_hash::robin_hash::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 973 · function

```
const typename U::value_type & pxr_tsl::detail_robin_hash::robin_hash::at(const K & key,std::size_t hash) const
```

Границы Ctags · строки 973–980

```
974 Объявляет — auto it = find(key, hash);
975 Если (it != cend())
976   Возвращает it.value()
977 Иначе
978   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::out_of_range, "Couldn't find key.")
```

<a id="sym-762210"></a>

## pxr_tsl::detail_robin_hash::robin_hash::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 984 · function

```
U::value_type & pxr_tsl::detail_robin_hash::robin_hash::operator [](K && key)
```

Границы Ctags · строки 984–986

```
985 Возвращает try_emplace(std::forward<K>(key)).first.value()
```

<a id="sym-762211"></a>

## pxr_tsl::detail_robin_hash::robin_hash::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 989 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::count(const K & key) const
```

AST · строки 989–991

```
990 Возвращает count(key, hash_key(key))
```

<a id="sym-762212"></a>

## pxr_tsl::detail_robin_hash::robin_hash::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 994 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::count(const K & key,std::size_t hash) const
```

AST · строки 994–1000

```
995 Если (find(key, hash) != cend())
996   Возвращает 1
997 Иначе
998   Возвращает 0
```

<a id="sym-762213"></a>

## pxr_tsl::detail_robin_hash::robin_hash::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1003 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::find(const K & key)
```

AST · строки 1003–1005

```
1004 Возвращает find_impl(key, hash_key(key))
```

<a id="sym-762214"></a>

## pxr_tsl::detail_robin_hash::robin_hash::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1008 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::find(const K & key,std::size_t hash)
```

Возвращает результат find_impl с аргументами key, hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1010

```
1009 Возвращает find_impl(key, hash)
```

<a id="sym-762215"></a>

## pxr_tsl::detail_robin_hash::robin_hash::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1013 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::find(const K & key) const
```

AST · строки 1013–1015

```
1014 Возвращает find_impl(key, hash_key(key))
```

<a id="sym-762216"></a>

## pxr_tsl::detail_robin_hash::robin_hash::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1018 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::find(const K & key,std::size_t hash) const
```

Возвращает результат find_impl с аргументами key, hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1020

```
1019 Возвращает find_impl(key, hash)
```

<a id="sym-762217"></a>

## pxr_tsl::detail_robin_hash::robin_hash::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1023 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::contains(const K & key) const
```

AST · строки 1023–1025

```
1024 Возвращает contains(key, hash_key(key))
```

<a id="sym-762218"></a>

## pxr_tsl::detail_robin_hash::robin_hash::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1028 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::contains(const K & key,std::size_t hash) const
```

AST · строки 1028–1030

```
1029 Возвращает count(key, hash) != 0
```

<a id="sym-762219"></a>

## pxr_tsl::detail_robin_hash::robin_hash::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1033 · function

```
std::pair<iterator,iterator> pxr_tsl::detail_robin_hash::robin_hash::equal_range(const K & key)
```

AST · строки 1033–1035

```
1034 Возвращает equal_range(key, hash_key(key))
```

<a id="sym-762220"></a>

## pxr_tsl::detail_robin_hash::robin_hash::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1038 · function

```
std::pair<iterator,iterator> pxr_tsl::detail_robin_hash::robin_hash::equal_range(const K & key,std::size_t hash)
```

AST · строки 1038–1041

```
1039 Объявляет — iterator it = find(key, hash);
1040 Возвращает std::make_pair(it, (it == end()) ? it : std::next(it))
```

<a id="sym-762221"></a>

## pxr_tsl::detail_robin_hash::robin_hash::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1044 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::detail_robin_hash::robin_hash::equal_range(const K & key) const
```

AST · строки 1044–1046

```
1045 Возвращает equal_range(key, hash_key(key))
```

<a id="sym-762222"></a>

## pxr_tsl::detail_robin_hash::robin_hash::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1049 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::detail_robin_hash::robin_hash::equal_range(const K & key,std::size_t hash) const
```

AST · строки 1049–1053

```
1051 Объявляет — const_iterator it = find(key, hash);
1052 Возвращает std::make_pair(it, (it == cend()) ? it : std::next(it))
```

<a id="sym-762223"></a>

## pxr_tsl::detail_robin_hash::robin_hash::bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1058 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::bucket_count() const
```

AST · строки 1058–1058

```
1058 Возвращает m_bucket_count
```

<a id="sym-762224"></a>

## pxr_tsl::detail_robin_hash::robin_hash::max_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1060 · function

```
size_type pxr_tsl::detail_robin_hash::robin_hash::max_bucket_count() const
```

AST · строки 1060–1063

```
1061 Возвращает std::min(GrowthPolicy::max_bucket_count(), m_buckets_data.max_size())
```

<a id="sym-762225"></a>

## pxr_tsl::detail_robin_hash::robin_hash::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1068 · function

```
float pxr_tsl::detail_robin_hash::robin_hash::load_factor() const
```

AST · строки 1068–1074

```
1069 Если (bucket_count() == 0)
1070   Возвращает 0
1073 Возвращает float(m_nb_elements) / float(bucket_count())
```

<a id="sym-762226"></a>

## pxr_tsl::detail_robin_hash::robin_hash::min_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1076 · function

```
float pxr_tsl::detail_robin_hash::robin_hash::min_load_factor() const
```

AST · строки 1076–1076

```
1076 Возвращает m_min_load_factor
```

<a id="sym-762227"></a>

## pxr_tsl::detail_robin_hash::robin_hash::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1078 · function

```
float pxr_tsl::detail_robin_hash::robin_hash::max_load_factor() const
```

AST · строки 1078–1078

```
1078 Возвращает m_max_load_factor
```

<a id="sym-762228"></a>

## pxr_tsl::detail_robin_hash::robin_hash::min_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1080 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::min_load_factor(float ml)
```

AST · строки 1080–1083

```
1081 Записывает в m_min_load_factor значение clamp(ml, float(MINIMUM_MIN_LOAD_FACTOR), float(MAXIMUM_MIN_LOAD_FACTOR))
```

<a id="sym-762229"></a>

## pxr_tsl::detail_robin_hash::robin_hash::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1085 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::max_load_factor(float ml)
```

AST · строки 1085–1090

```
1086 Записывает в m_max_load_factor значение clamp(ml, float(MINIMUM_MAX_LOAD_FACTOR), float(MAXIMUM_MAX_LOAD_FACTOR))
1088 Записывает в m_load_threshold значение size_type(float(bucket_count()) * m_max_load_factor)
1089 Вызывает pxr_tsl_rh_assert(bucket_count() == 0 || m_load_threshold < bucket_count())
```

<a id="sym-762230"></a>

## pxr_tsl::detail_robin_hash::robin_hash::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1092 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::rehash(size_type count_)
```

AST · строки 1092–1096

```
1093 Записывает в count_ значение std::max(count_, size_type(std::ceil(float(size()) / max_load_factor())))
1095 Вызывает rehash_impl(count_)
```

<a id="sym-762231"></a>

## pxr_tsl::detail_robin_hash::robin_hash::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1098 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::reserve(size_type count_)
```

AST · строки 1098–1100

```
1099 Вызывает rehash(size_type(std::ceil(float(count_) / max_load_factor())))
```

<a id="sym-762232"></a>

## pxr_tsl::detail_robin_hash::robin_hash::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1105 · function

```
hasher pxr_tsl::detail_robin_hash::robin_hash::hash_function() const
```

AST · строки 1105–1105

```
1105 Возвращает static_cast<const Hash&>(*this)
```

<a id="sym-762233"></a>

## pxr_tsl::detail_robin_hash::robin_hash::key_eq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1107 · function

```
key_equal pxr_tsl::detail_robin_hash::robin_hash::key_eq() const
```

AST · строки 1107–1107

```
1107 Возвращает static_cast<const KeyEqual&>(*this)
```

<a id="sym-762234"></a>

## pxr_tsl::detail_robin_hash::robin_hash::mutable_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1112 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::mutable_iterator(const_iterator pos)
```

AST · строки 1112–1114

```
1113 Возвращает iterator(const_cast<bucket_entry*>(pos.m_bucket))
```

<a id="sym-762235"></a>

## pxr_tsl::detail_robin_hash::robin_hash::serialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1117 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::serialize(Serializer & serializer) const
```

Передаёт управление serialize_impl с аргументами serializer. Сам вызов записан как отдельная инструкция.

AST · строки 1117–1119

```
1118 Вызывает serialize_impl(serializer)
```

<a id="sym-762236"></a>

## pxr_tsl::detail_robin_hash::robin_hash::deserialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1122 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::deserialize(Deserializer & deserializer,bool hash_compatible)
```

Передаёт управление deserialize_impl с аргументами deserializer, hash_compatible. Сам вызов записан как отдельная инструкция.

AST · строки 1122–1124

```
1123 Вызывает deserialize_impl(deserializer, hash_compatible)
```

<a id="sym-762237"></a>

## pxr_tsl::detail_robin_hash::robin_hash::hash_key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1128 · function

```
std::size_t pxr_tsl::detail_robin_hash::robin_hash::hash_key(const K & key) const
```

AST · строки 1128–1130

```
1129 Возвращает Hash::operator()(key)
```

<a id="sym-762238"></a>

## pxr_tsl::detail_robin_hash::robin_hash::compare_keys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1133 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::compare_keys(const K1 & key1,const K2 & key2) const
```

AST · строки 1133–1135

```
1134 Возвращает KeyEqual::operator()(key1, key2)
```

<a id="sym-762239"></a>

## pxr_tsl::detail_robin_hash::robin_hash::bucket_for_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1137 · function

```
std::size_t pxr_tsl::detail_robin_hash::robin_hash::bucket_for_hash(std::size_t hash) const
```

AST · строки 1137–1143

```
1138 Объявляет — const std::size_t bucket = GrowthPolicy::bucket_for_hash(hash);
1139 Вызывает pxr_tsl_rh_assert(bucket < m_bucket_count || (bucket == 0 && m_bucket_count == 0))
1142 Возвращает bucket
```

<a id="sym-762240"></a>

## pxr_tsl::detail_robin_hash::robin_hash::next_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1148 · function

```
std::size_t pxr_tsl::detail_robin_hash::robin_hash::next_bucket(std::size_t index) const
```

AST · строки 1148–1152

```
1149 Вызывает pxr_tsl_rh_assert(index < bucket_count())
1151 Возвращает (index + 1) & this->m_mask
```

<a id="sym-762241"></a>

## pxr_tsl::detail_robin_hash::robin_hash::next_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1157 · function

```
std::size_t pxr_tsl::detail_robin_hash::robin_hash::next_bucket(std::size_t index) const
```

AST · строки 1157–1162

```
1158 Вызывает pxr_tsl_rh_assert(index < bucket_count())
1160 Операция — index++
1161 Возвращает (index != bucket_count()) ? index : 0
```

<a id="sym-762242"></a>

## pxr_tsl::detail_robin_hash::robin_hash::find_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1165 · function

```
iterator pxr_tsl::detail_robin_hash::robin_hash::find_impl(const K & key,std::size_t hash)
```

AST · строки 1165–1168

```
1166 Возвращает mutable_iterator( static_cast<const robin_hash*>(this)->find(key, hash))
```

<a id="sym-762243"></a>

## pxr_tsl::detail_robin_hash::robin_hash::find_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1171 · function

```
const_iterator pxr_tsl::detail_robin_hash::robin_hash::find_impl(const K & key,std::size_t hash) const
```

AST · строки 1171–1189

```
1172 Объявляет — std::size_t ibucket = bucket_for_hash(hash);
1173 Объявляет — distance_type dist_from_ideal_bucket = 0;
1175 Цикл с условием — while (dist_from_ideal_bucket <= m_buckets[ibucket].dist_from_ideal_bucket())
1177   Если (PXR_TSL_RH_LIKELY( (!USE_STORED_HASH_ON_LOOKUP || m_buckets[ibucket].bucket_hash_equal(hash)) && compare_keys(KeySelect()(m_buckets[ibucket].value()), key)))
1181     Возвращает const_iterator(m_buckets + ibucket)
1184   Записывает в ibucket значение next_bucket(ibucket)
1185   Операция — dist_from_ideal_bucket++
1188 Возвращает cend()
```

<a id="sym-762244"></a>

## pxr_tsl::detail_robin_hash::robin_hash::erase_from_bucket

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1191 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::erase_from_bucket(iterator pos)
```

AST · строки 1191–1220

```
1192 Вызывает pos.m_bucket->clear()
1193 Операция — m_nb_elements--
1202 Объявляет — std::size_t previous_ibucket = static_cast<std::size_t>(pos.m_bucket - m_buckets);
1204 Объявляет — std::size_t ibucket = next_bucket(previous_ibucket);
1206 Цикл с условием — while (m_buckets[ibucket].dist_from_ideal_bucket() > 0)
1207   Вызывает pxr_tsl_rh_assert(m_buckets[previous_ibucket].empty())
1209   Объявляет — const distance_type new_distance = distance_type(m_buckets[ibucket].dist_from_ideal_bucket() - 1);
1211   Вызывает m_buckets[previous_ibucket].set_value_of_empty_bucket( new_distance, m_buckets[ibucket].truncated_hash(), std::move(m_buckets[ibucket].value()))
1214   Вызывает m_buckets[ibucket].clear()
1216   Записывает в previous_ibucket значение ibucket
1217   Записывает в ibucket значение next_bucket(ibucket)
1219 Записывает в m_try_shrink_on_next_insert значение true
```

<a id="sym-762245"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1223 · function

```
std::pair<iterator,bool> pxr_tsl::detail_robin_hash::robin_hash::insert_impl(const K & key,Args &&...value_type_args)
```

AST · строки 1223–1269

```
1225 Объявляет — const std::size_t hash = hash_key(key);
1227 Объявляет — std::size_t ibucket = bucket_for_hash(hash);
1228 Объявляет — distance_type dist_from_ideal_bucket = 0;
1230 Цикл с условием — while (dist_from_ideal_bucket <= m_buckets[ibucket].dist_from_ideal_bucket())
1232   Если ((!USE_STORED_HASH_ON_LOOKUP || m_buckets[ibucket].bucket_hash_equal(hash)) && compare_keys(KeySelect()(m_buckets[ibucket].value()), key))
1235     Возвращает std::make_pair(iterator(m_buckets + ibucket), false)
1238   Записывает в ibucket значение next_bucket(ibucket)
1239   Операция — dist_from_ideal_bucket++
1242 Цикл с условием — while (rehash_on_extreme_load(dist_from_ideal_bucket))
1243   Записывает в ibucket значение bucket_for_hash(hash)
1244   Записывает в dist_from_ideal_bucket значение 0
1246   Цикл с условием — while (dist_from_ideal_bucket <= m_buckets[ibucket].dist_from_ideal_bucket())
1248     Записывает в ibucket значение next_bucket(ibucket)
1249     Операция — dist_from_ideal_bucket++
1253 Если (m_buckets[ibucket].empty())
1254   Вызывает m_buckets[ibucket].set_value_of_empty_bucket( dist_from_ideal_bucket, bucket_entry::truncate_hash(hash), std::forward<Args>(value_type_args)...)
1257 Иначе
1258   Вызывает insert_value(ibucket, dist_from_ideal_bucket, bucket_entry::truncate_hash(hash), std::forward<Args>(value_type_args)...)
1263 Операция — m_nb_elements++
1268 Возвращает std::make_pair(iterator(m_buckets + ibucket), true)
```

<a id="sym-762246"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1272 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::insert_value(std::size_t ibucket,distance_type dist_from_ideal_bucket,truncated_hash_type hash,Args &&...value_type_args)
```

AST · строки 1272–1276

```
1274 Объявляет — value_type value(std::forward<Args>(value_type_args)...);
1275 Вызывает insert_value_impl(ibucket, dist_from_ideal_bucket, hash, value)
```

<a id="sym-762247"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1278 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::insert_value(std::size_t ibucket,distance_type dist_from_ideal_bucket,truncated_hash_type hash,value_type && value)
```

Передаёт управление insert_value_impl с аргументами ibucket, dist_from_ideal_bucket, hash, value. Сам вызов записан как отдельная инструкция.

AST · строки 1278–1281

```
1280 Вызывает insert_value_impl(ibucket, dist_from_ideal_bucket, hash, value)
```

<a id="sym-762248"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_value_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1291 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::insert_value_impl(std::size_t ibucket,distance_type dist_from_ideal_bucket,truncated_hash_type hash,value_type & value)
```

AST · строки 1291–1323

```
1294 Вызывает pxr_tsl_rh_assert(dist_from_ideal_bucket > m_buckets[ibucket].dist_from_ideal_bucket())
1296 Вызывает m_buckets[ibucket].swap_with_value_in_bucket(dist_from_ideal_bucket, hash, value)
1298 Записывает в ibucket значение next_bucket(ibucket)
1299 Операция — dist_from_ideal_bucket++
1301 Цикл с условием — while (!m_buckets[ibucket].empty())
1302   Если (dist_from_ideal_bucket > m_buckets[ibucket].dist_from_ideal_bucket())
1304     Если (dist_from_ideal_bucket > bucket_entry::DIST_FROM_IDEAL_BUCKET_LIMIT)
1310       Записывает в m_grow_on_next_insert значение true
1313     Вызывает m_buckets[ibucket].swap_with_value_in_bucket(dist_from_ideal_bucket, hash, value)
1317   Записывает в ibucket значение next_bucket(ibucket)
1318   Операция — dist_from_ideal_bucket++
1321 Вызывает m_buckets[ibucket].set_value_of_empty_bucket(dist_from_ideal_bucket, hash, std::move(value))
```

<a id="sym-762249"></a>

## pxr_tsl::detail_robin_hash::robin_hash::rehash_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1325 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::rehash_impl(size_type count_)
```

AST · строки 1325–1349

```
1326 Объявляет — robin_hash new_table(count_, static_cast<Hash&>(*this), static_cast<KeyEqual&>(*this), get_allocator(), m_min_load_factor, m_max_load_factor);
1329 Вызывает pxr_tsl_rh_assert(size() <= new_table.m_load_threshold)
1331 Объявляет — const bool use_stored_hash = USE_STORED_HASH_ON_REHASH(new_table.bucket_count());
1333 Перебор — for (auto& bucket : m_buckets_data)
1334   Если (bucket.empty())
1335     Переходит к следующей итерации — continue;
1338   Объявляет — const std::size_t hash = use_stored_hash ? bucket.truncated_hash() : new_table.hash_key(KeySelect()(bucket.value()));
1342   Вызывает new_table.insert_value_on_rehash(new_table.bucket_for_hash(hash), 0, bucket_entry::truncate_hash(hash), std::move(bucket.value()))
1347 Записывает в new_table.m_nb_elements значение m_nb_elements
1348 Вызывает new_table.swap(*this)
```

<a id="sym-762250"></a>

## pxr_tsl::detail_robin_hash::robin_hash::clear_and_shrink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1351 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::clear_and_shrink()
```

AST · строки 1351–1360

```
1352 Вызывает GrowthPolicy::clear()
1353 Вызывает m_buckets_data.clear()
1354 Записывает в m_buckets значение static_empty_bucket_ptr()
1355 Записывает в m_bucket_count значение 0
1356 Записывает в m_nb_elements значение 0
1357 Записывает в m_load_threshold значение 0
1358 Записывает в m_grow_on_next_insert значение false
1359 Записывает в m_try_shrink_on_next_insert значение false
```

<a id="sym-762251"></a>

## pxr_tsl::detail_robin_hash::robin_hash::insert_value_on_rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1362 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::insert_value_on_rehash(std::size_t ibucket,distance_type dist_from_ideal_bucket,truncated_hash_type hash,value_type && value)
```

AST · строки 1362–1381

```
1365 Цикл с условием — while (true)
1366   Если (dist_from_ideal_bucket > m_buckets[ibucket].dist_from_ideal_bucket())
1368     Если (m_buckets[ibucket].empty())
1369       Вызывает m_buckets[ibucket].set_value_of_empty_bucket(dist_from_ideal_bucket, hash, std::move(value))
1371       Завершает вызов без значения
1372     Иначе
1373       Вызывает m_buckets[ibucket].swap_with_value_in_bucket(dist_from_ideal_bucket, hash, value)
1378   Операция — dist_from_ideal_bucket++
1379   Записывает в ibucket значение next_bucket(ibucket)
```

<a id="sym-762252"></a>

## pxr_tsl::detail_robin_hash::robin_hash::rehash_on_extreme_load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1390 · function

```
bool pxr_tsl::detail_robin_hash::robin_hash::rehash_on_extreme_load(distance_type curr_dist_from_ideal_bucket)
```

AST · строки 1390–1411

```
1391 Если (m_grow_on_next_insert || curr_dist_from_ideal_bucket > bucket_entry::DIST_FROM_IDEAL_BUCKET_LIMIT || size() >= m_load_threshold)
1395   Вызывает rehash_impl(GrowthPolicy::next_bucket_count())
1396   Записывает в m_grow_on_next_insert значение false
1398   Возвращает true
1401 Если (m_try_shrink_on_next_insert)
1402   Записывает в m_try_shrink_on_next_insert значение false
1403   Если (m_min_load_factor != 0.0f && load_factor() < m_min_load_factor)
1404     Вызывает reserve(size() + 1)
1406     Возвращает true
1410 Возвращает false
```

<a id="sym-762253"></a>

## pxr_tsl::detail_robin_hash::robin_hash::serialize_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1414 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::serialize_impl(Serializer & serializer) const
```

AST · строки 1414–1453

```
1415 Объявляет — const slz_size_type version = SERIALIZATION_PROTOCOL_VERSION;
1416 Вызывает serializer(version)
1421 Объявляет — const std::int16_t hash_stored_for_bucket = static_cast<std::int16_t>(STORE_HASH);
1423 Вызывает serializer(hash_stored_for_bucket)
1425 Объявляет — const slz_size_type nb_elements = m_nb_elements;
1426 Вызывает serializer(nb_elements)
1428 Объявляет — const slz_size_type bucket_count = m_buckets_data.size();
1429 Вызывает serializer(bucket_count)
1431 Объявляет — const float min_load_factor = m_min_load_factor;
1432 Вызывает serializer(min_load_factor)
1434 Объявляет — const float max_load_factor = m_max_load_factor;
1435 Вызывает serializer(max_load_factor)
1437 Перебор — for (const bucket_entry& bucket : m_buckets_data)
1438   Если (bucket.empty())
1439     Объявляет — const std::int16_t empty_bucket = bucket_entry::EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET;
1441     Вызывает serializer(empty_bucket)
1442   Иначе
1443     Объявляет — const std::int16_t dist_from_ideal_bucket = bucket.dist_from_ideal_bucket();
1445     Вызывает serializer(dist_from_ideal_bucket)
1446     Если (STORE_HASH)
1447       Объявляет — const std::uint32_t truncated_hash = bucket.truncated_hash();
1448       Вызывает serializer(truncated_hash)
1450     Вызывает serializer(bucket.value())
```

<a id="sym-762254"></a>

## pxr_tsl::detail_robin_hash::robin_hash::deserialize_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1456 · function

```
void pxr_tsl::detail_robin_hash::robin_hash::deserialize_impl(Deserializer & deserializer,bool hash_compatible)
```

AST · строки 1456–1568

```
1457 Вызывает pxr_tsl_rh_assert(m_buckets_data.empty())
1459 Объявляет — const slz_size_type version = deserialize_value<slz_size_type>(deserializer);
1463 Если (version != SERIALIZATION_PROTOCOL_VERSION)
1464   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::runtime_error, "Can't deserialize the ordered_map/set. " "The protocol version header is invalid.")
1469 Объявляет — const bool hash_stored_for_bucket = deserialize_value<std::int16_t>(deserializer) ? true : false;
1471 Если (hash_compatible && STORE_HASH != hash_stored_for_bucket)
1472   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE( std::runtime_error, "Can't deserialize a map with a different StoreHash " "than the one used during the serialization when " "hash compatibility is used")
1479 Объявляет — const slz_size_type nb_elements = deserialize_value<slz_size_type>(deserializer);
1481 Объявляет — const slz_size_type bucket_count_ds = deserialize_value<slz_size_type>(deserializer);
1483 Объявляет — const float min_load_factor = deserialize_value<float>(deserializer);
1484 Объявляет — const float max_load_factor = deserialize_value<float>(deserializer);
1486 Если (min_load_factor < MINIMUM_MIN_LOAD_FACTOR || min_load_factor > MAXIMUM_MIN_LOAD_FACTOR)
1488   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE( std::runtime_error, "Invalid min_load_factor. Check that the serializer " "and deserializer support floats correctly as they " "can be converted implicitly to ints.")
1495 Если (max_load_factor < MINIMUM_MAX_LOAD_FACTOR || max_load_factor > MAXIMUM_MAX_LOAD_FACTOR)
1497   Вызывает PXR_TSL_RH_THROW_OR_TERMINATE( std::runtime_error, "Invalid max_load_factor. Check that the serializer " "and deserializer support floats correctly as they " "can be converted implicitly to ints.")
1504 Вызывает this->min_load_factor(min_load_factor)
1505 Вызывает this->max_load_factor(max_load_factor)
1507 Если (bucket_count_ds == 0)
1508   Вызывает pxr_tsl_rh_assert(nb_elements == 0)
1509   Завершает вызов без значения
1512 Если (!hash_compatible)
1513   Вызывает reserve(numeric_cast<size_type>(nb_elements, "Deserialized nb_elements is too big."))
1515   Цикл — for (slz_size_type ibucket = 0; ibucket < bucket_count_ds; ibucket++)
1516     Объявляет — const distance_type dist_from_ideal_bucket = deserialize_value<std::int16_t>(deserializer);
1518     Если (dist_from_ideal_bucket != bucket_entry::EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET)
1520       Если (hash_stored_for_bucket)
1521         Вызывает PXR_TSL_RH_UNUSED(deserialize_value<std::uint32_t>(deserializer))
1524       Вызывает insert(deserialize_value<value_type>(deserializer))
1528   Вызывает pxr_tsl_rh_assert(nb_elements == size())
1529 Иначе
1530   Записывает в m_bucket_count значение numeric_cast<size_type>( bucket_count_ds, "Deserialized bucket_count is too big.")
1533   Вызывает GrowthPolicy::operator=(GrowthPolicy(m_bucket_count))
1536   Если (m_bucket_count != bucket_count_ds)
1537     Вызывает PXR_TSL_RH_THROW_OR_TERMINATE(std::runtime_error, "The GrowthPolicy is not the same even " "though hash_compatible is true.")
1542   Записывает в m_nb_elements значение numeric_cast<size_type>( nb_elements, "Deserialized nb_elements is too big.")
1544   Вызывает m_buckets_data.resize(m_bucket_count)
1545   Записывает в m_buckets значение m_buckets_data.data()
1547   Перебор — for (bucket_entry& bucket : m_buckets_data)
1548     Объявляет — const distance_type dist_from_ideal_bucket = deserialize_value<std::int16_t>(deserializer);
1550     Если (dist_from_ideal_bucket != bucket_entry::EMPTY_MARKER_DIST_FROM_IDEAL_BUCKET)
1552       Объявляет — truncated_hash_type truncated_hash = 0;
1553       Если (hash_stored_for_bucket)
1554         Вызывает pxr_tsl_rh_assert(hash_stored_for_bucket)
1555         Записывает в truncated_hash значение deserialize_value<std::uint32_t>(deserializer)
1558       Вызывает bucket.set_value_of_empty_bucket( dist_from_ideal_bucket, truncated_hash, deserialize_value<value_type>(deserializer))
1564   Если (!m_buckets_data.empty())
1565     Вызывает m_buckets_data.back().set_as_last_bucket()
```

<a id="sym-762255"></a>

## pxr_tsl::detail_robin_hash::robin_hash::static_empty_bucket_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_hash.h, строка 1598 · function

```
bucket_entry * pxr_tsl::detail_robin_hash::robin_hash::static_empty_bucket_ptr()
```

AST · строки 1598–1602

```
1599 Объявляет — static bucket_entry empty_bucket(true);
1600 Вызывает pxr_tsl_rh_assert(empty_bucket.empty())
1601 Возвращает &empty_bucket
```

<a id="sym-762256"></a>

## pxr_tsl::robin_map::KeySelect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 105 · function

```
const key_type & pxr_tsl::robin_map::KeySelect::operator ()(const std::pair<Key,T> & key_value) const
```

Границы Ctags · строки 105–108

```
107 Возвращает key_value.first
```

<a id="sym-762257"></a>

## pxr_tsl::robin_map::KeySelect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 110 · function

```
key_type & pxr_tsl::robin_map::KeySelect::operator ()(std::pair<Key,T> & key_value)
```

Границы Ctags · строки 110–112

```
111 Возвращает key_value.first
```

<a id="sym-762258"></a>

## pxr_tsl::robin_map::ValueSelect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 119 · function

```
const value_type & pxr_tsl::robin_map::ValueSelect::operator ()(const std::pair<Key,T> & key_value) const
```

Границы Ctags · строки 119–122

```
121 Возвращает key_value.second
```

<a id="sym-762259"></a>

## pxr_tsl::robin_map::ValueSelect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 124 · function

```
value_type & pxr_tsl::robin_map::ValueSelect::operator ()(std::pair<Key,T> & key_value)
```

Границы Ctags · строки 124–126

```
125 Возвращает key_value.second
```

<a id="sym-762260"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 153 · function

```
pxr_tsl::robin_map::robin_map()
```

AST · строки 153–153

```
153 Инициализирует — : robin_map(ht::DEFAULT_INIT_BUCKETS_SIZE)
153 Пустое тело функции.
```

<a id="sym-762261"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 155 · function

```
pxr_tsl::robin_map::robin_map(size_type bucket_count,const Hash & hash=Hash (),const KeyEqual & equal=KeyEqual (),const Allocator & alloc=Allocator ())
```

AST · строки 155–158

```
158 Инициализирует — : m_ht(bucket_count, hash, equal, alloc)
158 Пустое тело функции.
```

<a id="sym-762262"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 160 · function

```
pxr_tsl::robin_map::robin_map(size_type bucket_count,const Allocator & alloc)
```

AST · строки 160–161

```
161 Инициализирует — : robin_map(bucket_count, Hash(), KeyEqual(), alloc)
161 Пустое тело функции.
```

<a id="sym-762263"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 163 · function

```
pxr_tsl::robin_map::robin_map(size_type bucket_count,const Hash & hash,const Allocator & alloc)
```

AST · строки 163–164

```
164 Инициализирует — : robin_map(bucket_count, hash, KeyEqual(), alloc)
164 Пустое тело функции.
```

<a id="sym-762264"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 166 · function

```
pxr_tsl::robin_map::robin_map(const Allocator & alloc)
```

AST · строки 166–167

```
167 Инициализирует — : robin_map(ht::DEFAULT_INIT_BUCKETS_SIZE, alloc)
167 Пустое тело функции.
```

<a id="sym-762265"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 170 · function

```
pxr_tsl::robin_map::robin_map(InputIt first,InputIt last,size_type bucket_count=ht::DEFAULT_INIT_BUCKETS_SIZE,const Hash & hash=Hash (),const KeyEqual & equal=KeyEqual (),const Allocator & alloc=Allocator ())
```

AST · строки 170–176

```
174 Инициализирует — : robin_map(bucket_count, hash, equal, alloc)
175 Вызывает insert(first, last)
```

<a id="sym-762266"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 179 · function

```
pxr_tsl::robin_map::robin_map(InputIt first,InputIt last,size_type bucket_count,const Allocator & alloc)
```

AST · строки 179–181

```
181 Инициализирует — : robin_map(first, last, bucket_count, Hash(), KeyEqual(), alloc)
181 Пустое тело функции.
```

<a id="sym-762267"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 184 · function

```
pxr_tsl::robin_map::robin_map(InputIt first,InputIt last,size_type bucket_count,const Hash & hash,const Allocator & alloc)
```

AST · строки 184–186

```
186 Инициализирует — : robin_map(first, last, bucket_count, hash, KeyEqual(), alloc)
186 Пустое тело функции.
```

<a id="sym-762268"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 188 · function

```
pxr_tsl::robin_map::robin_map(std::initializer_list<value_type> init,size_type bucket_count=ht::DEFAULT_INIT_BUCKETS_SIZE,const Hash & hash=Hash (),const KeyEqual & equal=KeyEqual (),const Allocator & alloc=Allocator ())
```

AST · строки 188–192

```
192 Инициализирует — : robin_map(init.begin(), init.end(), bucket_count, hash, equal, alloc)
192 Пустое тело функции.
```

<a id="sym-762269"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 194 · function

```
pxr_tsl::robin_map::robin_map(std::initializer_list<value_type> init,size_type bucket_count,const Allocator & alloc)
```

AST · строки 194–197

```
196 Инициализирует — : robin_map(init.begin(), init.end(), bucket_count, Hash(), KeyEqual(), alloc)
197 Пустое тело функции.
```

<a id="sym-762270"></a>

## pxr_tsl::robin_map::robin_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 199 · function

```
pxr_tsl::robin_map::robin_map(std::initializer_list<value_type> init,size_type bucket_count,const Hash & hash,const Allocator & alloc)
```

AST · строки 199–202

```
201 Инициализирует — : robin_map(init.begin(), init.end(), bucket_count, hash, KeyEqual(), alloc)
202 Пустое тело функции.
```

<a id="sym-762271"></a>

## pxr_tsl::robin_map::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 204 · function

```
robin_map & pxr_tsl::robin_map::operator =(std::initializer_list<value_type> ilist)
```

Границы Ctags · строки 204–211

```
205 Вызывает m_ht.clear()
207 Вызывает m_ht.reserve(ilist.size())
208 Вызывает m_ht.insert(ilist.begin(), ilist.end())
210 Возвращает *this
```

<a id="sym-762272"></a>

## pxr_tsl::robin_map::get_allocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 213 · function

```
allocator_type pxr_tsl::robin_map::get_allocator() const
```

Возвращает результат m_ht.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает m_ht.get_allocator()
```

<a id="sym-762273"></a>

## pxr_tsl::robin_map::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 218 · function

```
iterator pxr_tsl::robin_map::begin()
```

Возвращает результат m_ht.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает m_ht.begin()
```

<a id="sym-762274"></a>

## pxr_tsl::robin_map::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 219 · function

```
const_iterator pxr_tsl::robin_map::begin() const
```

Возвращает результат m_ht.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает m_ht.begin()
```

<a id="sym-762275"></a>

## pxr_tsl::robin_map::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 220 · function

```
const_iterator pxr_tsl::robin_map::cbegin() const
```

Возвращает результат m_ht.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает m_ht.cbegin()
```

<a id="sym-762276"></a>

## pxr_tsl::robin_map::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 222 · function

```
iterator pxr_tsl::robin_map::end()
```

Возвращает результат m_ht.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает m_ht.end()
```

<a id="sym-762277"></a>

## pxr_tsl::robin_map::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 223 · function

```
const_iterator pxr_tsl::robin_map::end() const
```

Возвращает результат m_ht.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает m_ht.end()
```

<a id="sym-762278"></a>

## pxr_tsl::robin_map::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 224 · function

```
const_iterator pxr_tsl::robin_map::cend() const
```

Возвращает результат m_ht.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает m_ht.cend()
```

<a id="sym-762279"></a>

## pxr_tsl::robin_map::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 229 · function

```
bool pxr_tsl::robin_map::empty() const
```

Возвращает результат m_ht.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает m_ht.empty()
```

<a id="sym-762280"></a>

## pxr_tsl::robin_map::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 230 · function

```
size_type pxr_tsl::robin_map::size() const
```

Возвращает результат m_ht.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает m_ht.size()
```

<a id="sym-762281"></a>

## pxr_tsl::robin_map::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 231 · function

```
size_type pxr_tsl::robin_map::max_size() const
```

Возвращает результат m_ht.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает m_ht.max_size()
```

<a id="sym-762282"></a>

## pxr_tsl::robin_map::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 236 · function

```
void pxr_tsl::robin_map::clear()
```

Передаёт управление m_ht.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–236

```
236 Вызывает m_ht.clear()
```

<a id="sym-762283"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 238 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::insert(const value_type & value)
```

Возвращает результат m_ht.insert с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–240

```
239 Возвращает m_ht.insert(value)
```

<a id="sym-762284"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 244 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::insert(P && value)
```

AST · строки 244–246

```
245 Возвращает m_ht.emplace(std::forward<P>(value))
```

<a id="sym-762285"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 248 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::insert(value_type && value)
```

AST · строки 248–250

```
249 Возвращает m_ht.insert(std::move(value))
```

<a id="sym-762286"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 252 · function

```
iterator pxr_tsl::robin_map::insert(const_iterator hint,const value_type & value)
```

Возвращает результат m_ht.insert_hint с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает m_ht.insert_hint(hint, value)
```

<a id="sym-762287"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 258 · function

```
iterator pxr_tsl::robin_map::insert(const_iterator hint,P && value)
```

AST · строки 258–260

```
259 Возвращает m_ht.emplace_hint(hint, std::forward<P>(value))
```

<a id="sym-762288"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 262 · function

```
iterator pxr_tsl::robin_map::insert(const_iterator hint,value_type && value)
```

AST · строки 262–264

```
263 Возвращает m_ht.insert_hint(hint, std::move(value))
```

<a id="sym-762289"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 267 · function

```
void pxr_tsl::robin_map::insert(InputIt first,InputIt last)
```

Передаёт управление m_ht.insert с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 267–269

```
268 Вызывает m_ht.insert(first, last)
```

<a id="sym-762290"></a>

## pxr_tsl::robin_map::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 271 · function

```
void pxr_tsl::robin_map::insert(std::initializer_list<value_type> ilist)
```

AST · строки 271–273

```
272 Вызывает m_ht.insert(ilist.begin(), ilist.end())
```

<a id="sym-762291"></a>

## pxr_tsl::robin_map::insert_or_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 276 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::insert_or_assign(const key_type & k,M && obj)
```

AST · строки 276–278

```
277 Возвращает m_ht.insert_or_assign(k, std::forward<M>(obj))
```

<a id="sym-762292"></a>

## pxr_tsl::robin_map::insert_or_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 281 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::insert_or_assign(key_type && k,M && obj)
```

AST · строки 281–283

```
282 Возвращает m_ht.insert_or_assign(std::move(k), std::forward<M>(obj))
```

<a id="sym-762293"></a>

## pxr_tsl::robin_map::insert_or_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 286 · function

```
iterator pxr_tsl::robin_map::insert_or_assign(const_iterator hint,const key_type & k,M && obj)
```

AST · строки 286–288

```
287 Возвращает m_ht.insert_or_assign(hint, k, std::forward<M>(obj))
```

<a id="sym-762294"></a>

## pxr_tsl::robin_map::insert_or_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 291 · function

```
iterator pxr_tsl::robin_map::insert_or_assign(const_iterator hint,key_type && k,M && obj)
```

AST · строки 291–293

```
292 Возвращает m_ht.insert_or_assign(hint, std::move(k), std::forward<M>(obj))
```

<a id="sym-762295"></a>

## pxr_tsl::robin_map::emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 303 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::emplace(Args &&...args)
```

AST · строки 303–305

```
304 Возвращает m_ht.emplace(std::forward<Args>(args)...)
```

<a id="sym-762296"></a>

## pxr_tsl::robin_map::emplace_hint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 315 · function

```
iterator pxr_tsl::robin_map::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 315–317

```
316 Возвращает m_ht.emplace_hint(hint, std::forward<Args>(args)...)
```

<a id="sym-762297"></a>

## pxr_tsl::robin_map::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 320 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::try_emplace(const key_type & k,Args &&...args)
```

AST · строки 320–322

```
321 Возвращает m_ht.try_emplace(k, std::forward<Args>(args)...)
```

<a id="sym-762298"></a>

## pxr_tsl::robin_map::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 325 · function

```
std::pair<iterator,bool> pxr_tsl::robin_map::try_emplace(key_type && k,Args &&...args)
```

AST · строки 325–327

```
326 Возвращает m_ht.try_emplace(std::move(k), std::forward<Args>(args)...)
```

<a id="sym-762299"></a>

## pxr_tsl::robin_map::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 330 · function

```
iterator pxr_tsl::robin_map::try_emplace(const_iterator hint,const key_type & k,Args &&...args)
```

AST · строки 330–332

```
331 Возвращает m_ht.try_emplace_hint(hint, k, std::forward<Args>(args)...)
```

<a id="sym-762300"></a>

## pxr_tsl::robin_map::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 335 · function

```
iterator pxr_tsl::robin_map::try_emplace(const_iterator hint,key_type && k,Args &&...args)
```

AST · строки 335–338

```
336 Возвращает m_ht.try_emplace_hint(hint, std::move(k), std::forward<Args>(args)...)
```

<a id="sym-762301"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 340 · function

```
iterator pxr_tsl::robin_map::erase(iterator pos)
```

Возвращает результат m_ht.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает m_ht.erase(pos)
```

<a id="sym-762302"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 341 · function

```
iterator pxr_tsl::robin_map::erase(const_iterator pos)
```

Возвращает результат m_ht.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает m_ht.erase(pos)
```

<a id="sym-762303"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 342 · function

```
iterator pxr_tsl::robin_map::erase(const_iterator first,const_iterator last)
```

Возвращает результат m_ht.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–344

```
343 Возвращает m_ht.erase(first, last)
```

<a id="sym-762304"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 345 · function

```
size_type pxr_tsl::robin_map::erase(const key_type & key)
```

Возвращает результат m_ht.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает m_ht.erase(key)
```

<a id="sym-762305"></a>

## pxr_tsl::robin_map::erase_fast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 353 · function

```
void pxr_tsl::robin_map::erase_fast(iterator pos)
```

Возвращает результат m_ht.erase_fast с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает m_ht.erase_fast(pos)
```

<a id="sym-762306"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 360 · function

```
size_type pxr_tsl::robin_map::erase(const key_type & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.erase с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–362

```
361 Возвращает m_ht.erase(key, precalculated_hash)
```

<a id="sym-762307"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 372 · function

```
size_type pxr_tsl::robin_map::erase(const K & key)
```

Возвращает результат m_ht.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–374

```
373 Возвращает m_ht.erase(key)
```

<a id="sym-762308"></a>

## pxr_tsl::robin_map::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 386 · function

```
size_type pxr_tsl::robin_map::erase(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.erase с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–388

```
387 Возвращает m_ht.erase(key, precalculated_hash)
```

<a id="sym-762309"></a>

## pxr_tsl::robin_map::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 390 · function

```
void pxr_tsl::robin_map::swap(robin_map & other)
```

Передаёт управление other.m_ht.swap с аргументами m_ht. Сам вызов записан как отдельная инструкция.

AST · строки 390–390

```
390 Вызывает other.m_ht.swap(m_ht)
```

<a id="sym-762310"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 395 · function

```
T & pxr_tsl::robin_map::at(const Key & key)
```

Возвращает результат m_ht.at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 395–395

```
395 Возвращает m_ht.at(key)
```

<a id="sym-762311"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 402 · function

```
T & pxr_tsl::robin_map::at(const Key & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.at с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 402–404

```
403 Возвращает m_ht.at(key, precalculated_hash)
```

<a id="sym-762312"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 406 · function

```
const T & pxr_tsl::robin_map::at(const Key & key) const
```

Возвращает результат m_ht.at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–406

```
406 Возвращает m_ht.at(key)
```

<a id="sym-762313"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 411 · function

```
const T & pxr_tsl::robin_map::at(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.at с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 411–413

```
412 Возвращает m_ht.at(key, precalculated_hash)
```

<a id="sym-762314"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 423 · function

```
T & pxr_tsl::robin_map::at(const K & key)
```

Возвращает результат m_ht.at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 423–425

```
424 Возвращает m_ht.at(key)
```

<a id="sym-762315"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 437 · function

```
T & pxr_tsl::robin_map::at(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.at с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 437–439

```
438 Возвращает m_ht.at(key, precalculated_hash)
```

<a id="sym-762316"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 447 · function

```
const T & pxr_tsl::robin_map::at(const K & key) const
```

Возвращает результат m_ht.at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 447–449

```
448 Возвращает m_ht.at(key)
```

<a id="sym-762317"></a>

## pxr_tsl::robin_map::at

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 457 · function

```
const T & pxr_tsl::robin_map::at(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.at с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 457–459

```
458 Возвращает m_ht.at(key, precalculated_hash)
```

<a id="sym-762318"></a>

## pxr_tsl::robin_map::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 461 · function

```
T & pxr_tsl::robin_map::operator [](const Key & key)
```

Возвращает результат индексирования m_ht значением key. Проверка допустимости индекса внутри оператора [] зависит от типа m_ht.

Границы Ctags · строки 461–461

```
461 Возвращает m_ht[key]
```

<a id="sym-762319"></a>

## pxr_tsl::robin_map::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 462 · function

```
T & pxr_tsl::robin_map::operator [](Key && key)
```

Границы Ctags · строки 462–462

```
462 Возвращает m_ht[std::move(key)]
```

<a id="sym-762320"></a>

## pxr_tsl::robin_map::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 464 · function

```
size_type pxr_tsl::robin_map::count(const Key & key) const
```

Возвращает результат m_ht.count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает m_ht.count(key)
```

<a id="sym-762321"></a>

## pxr_tsl::robin_map::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 471 · function

```
size_type pxr_tsl::robin_map::count(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.count с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–473

```
472 Возвращает m_ht.count(key, precalculated_hash)
```

<a id="sym-762322"></a>

## pxr_tsl::robin_map::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 483 · function

```
size_type pxr_tsl::robin_map::count(const K & key) const
```

Возвращает результат m_ht.count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–485

```
484 Возвращает m_ht.count(key)
```

<a id="sym-762323"></a>

## pxr_tsl::robin_map::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 497 · function

```
size_type pxr_tsl::robin_map::count(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.count с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–499

```
498 Возвращает m_ht.count(key, precalculated_hash)
```

<a id="sym-762324"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 501 · function

```
iterator pxr_tsl::robin_map::find(const Key & key)
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает m_ht.find(key)
```

<a id="sym-762325"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 508 · function

```
iterator pxr_tsl::robin_map::find(const Key & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–510

```
509 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762326"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 512 · function

```
const_iterator pxr_tsl::robin_map::find(const Key & key) const
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает m_ht.find(key)
```

<a id="sym-762327"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 517 · function

```
const_iterator pxr_tsl::robin_map::find(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–519

```
518 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762328"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 529 · function

```
iterator pxr_tsl::robin_map::find(const K & key)
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–531

```
530 Возвращает m_ht.find(key)
```

<a id="sym-762329"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 543 · function

```
iterator pxr_tsl::robin_map::find(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–545

```
544 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762330"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 553 · function

```
const_iterator pxr_tsl::robin_map::find(const K & key) const
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–555

```
554 Возвращает m_ht.find(key)
```

<a id="sym-762331"></a>

## pxr_tsl::robin_map::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 567 · function

```
const_iterator pxr_tsl::robin_map::find(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–569

```
568 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762332"></a>

## pxr_tsl::robin_map::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 571 · function

```
bool pxr_tsl::robin_map::contains(const Key & key) const
```

Возвращает результат m_ht.contains с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–571

```
571 Возвращает m_ht.contains(key)
```

<a id="sym-762333"></a>

## pxr_tsl::robin_map::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 578 · function

```
bool pxr_tsl::robin_map::contains(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.contains с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–580

```
579 Возвращает m_ht.contains(key, precalculated_hash)
```

<a id="sym-762334"></a>

## pxr_tsl::robin_map::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 590 · function

```
bool pxr_tsl::robin_map::contains(const K & key) const
```

Возвращает результат m_ht.contains с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–592

```
591 Возвращает m_ht.contains(key)
```

<a id="sym-762335"></a>

## pxr_tsl::robin_map::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 604 · function

```
bool pxr_tsl::robin_map::contains(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.contains с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–606

```
605 Возвращает m_ht.contains(key, precalculated_hash)
```

<a id="sym-762336"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 608 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_map::equal_range(const Key & key)
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–610

```
609 Возвращает m_ht.equal_range(key)
```

<a id="sym-762337"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 617 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_map::equal_range(const Key & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762338"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 622 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_map::equal_range(const Key & key) const
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–624

```
623 Возвращает m_ht.equal_range(key)
```

<a id="sym-762339"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 629 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_map::equal_range(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762340"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 642 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_map::equal_range(const K & key)
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–644

```
643 Возвращает m_ht.equal_range(key)
```

<a id="sym-762341"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 656 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_map::equal_range(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762342"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 667 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_map::equal_range(const K & key) const
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–669

```
668 Возвращает m_ht.equal_range(key)
```

<a id="sym-762343"></a>

## pxr_tsl::robin_map::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 677 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_map::equal_range(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762344"></a>

## pxr_tsl::robin_map::bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 685 · function

```
size_type pxr_tsl::robin_map::bucket_count() const
```

Возвращает результат m_ht.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–685

```
685 Возвращает m_ht.bucket_count()
```

<a id="sym-762345"></a>

## pxr_tsl::robin_map::max_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 686 · function

```
size_type pxr_tsl::robin_map::max_bucket_count() const
```

Возвращает результат m_ht.max_bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–686

```
686 Возвращает m_ht.max_bucket_count()
```

<a id="sym-762346"></a>

## pxr_tsl::robin_map::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 691 · function

```
float pxr_tsl::robin_map::load_factor() const
```

Возвращает результат m_ht.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–691

```
691 Возвращает m_ht.load_factor()
```

<a id="sym-762347"></a>

## pxr_tsl::robin_map::min_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 693 · function

```
float pxr_tsl::robin_map::min_load_factor() const
```

Возвращает результат m_ht.min_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–693

```
693 Возвращает m_ht.min_load_factor()
```

<a id="sym-762348"></a>

## pxr_tsl::robin_map::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 694 · function

```
float pxr_tsl::robin_map::max_load_factor() const
```

Возвращает результат m_ht.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает m_ht.max_load_factor()
```

<a id="sym-762349"></a>

## pxr_tsl::robin_map::min_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 705 · function

```
void pxr_tsl::robin_map::min_load_factor(float ml)
```

Передаёт управление m_ht.min_load_factor с аргументами ml. Сам вызов записан как отдельная инструкция.

AST · строки 705–705

```
705 Вызывает m_ht.min_load_factor(ml)
```

<a id="sym-762350"></a>

## pxr_tsl::robin_map::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 706 · function

```
void pxr_tsl::robin_map::max_load_factor(float ml)
```

Передаёт управление m_ht.max_load_factor с аргументами ml. Сам вызов записан как отдельная инструкция.

AST · строки 706–706

```
706 Вызывает m_ht.max_load_factor(ml)
```

<a id="sym-762351"></a>

## pxr_tsl::robin_map::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 708 · function

```
void pxr_tsl::robin_map::rehash(size_type count_)
```

Передаёт управление m_ht.rehash с аргументами count_. Сам вызов записан как отдельная инструкция.

AST · строки 708–708

```
708 Вызывает m_ht.rehash(count_)
```

<a id="sym-762352"></a>

## pxr_tsl::robin_map::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 709 · function

```
void pxr_tsl::robin_map::reserve(size_type count_)
```

Передаёт управление m_ht.reserve с аргументами count_. Сам вызов записан как отдельная инструкция.

AST · строки 709–709

```
709 Вызывает m_ht.reserve(count_)
```

<a id="sym-762353"></a>

## pxr_tsl::robin_map::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 714 · function

```
hasher pxr_tsl::robin_map::hash_function() const
```

Возвращает результат m_ht.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–714

```
714 Возвращает m_ht.hash_function()
```

<a id="sym-762354"></a>

## pxr_tsl::robin_map::key_eq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 715 · function

```
key_equal pxr_tsl::robin_map::key_eq() const
```

Возвращает результат m_ht.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–715

```
715 Возвращает m_ht.key_eq()
```

<a id="sym-762355"></a>

## pxr_tsl::robin_map::mutable_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 724 · function

```
iterator pxr_tsl::robin_map::mutable_iterator(const_iterator pos)
```

Возвращает результат m_ht.mutable_iterator с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–726

```
725 Возвращает m_ht.mutable_iterator(pos)
```

<a id="sym-762356"></a>

## pxr_tsl::robin_map::serialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 742 · function

```
void pxr_tsl::robin_map::serialize(Serializer & serializer) const
```

Передаёт управление m_ht.serialize с аргументами serializer. Сам вызов записан как отдельная инструкция.

AST · строки 742–744

```
743 Вызывает m_ht.serialize(serializer)
```

<a id="sym-762357"></a>

## pxr_tsl::robin_map::deserialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 773 · function

```
robin_map pxr_tsl::robin_map::deserialize(Deserializer & deserializer,bool hash_compatible=false)
```

AST · строки 773–779

```
775 Объявляет — robin_map map(0);
776 Вызывает map.m_ht.deserialize(deserializer, hash_compatible)
778 Возвращает map
```

<a id="sym-762358"></a>

## pxr_tsl::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 781 · function

```
bool pxr_tsl::operator ==(const robin_map & lhs,const robin_map & rhs)
```

AST · строки 781–795

```
782 Если (lhs.size() != rhs.size())
783   Возвращает false
786 Перебор — for (const auto& element_lhs : lhs)
787   Объявляет — const auto it_element_rhs = rhs.find(element_lhs.first);
788   Если (it_element_rhs == rhs.cend() || element_lhs.second != it_element_rhs->second)
790     Возвращает false
794 Возвращает true
```

<a id="sym-762359"></a>

## pxr_tsl::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 797 · function

```
bool pxr_tsl::operator !=(const robin_map & lhs,const robin_map & rhs)
```

AST · строки 797–799

```
798 Возвращает !operator==(lhs, rhs)
```

<a id="sym-762360"></a>

## pxr_tsl::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_map.h, строка 801 · function

```
void pxr_tsl::swap(robin_map & lhs,robin_map & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 801–801

```
801 Вызывает lhs.swap(rhs)
```

<a id="sym-762361"></a>

## pxr_tsl::robin_set::KeySelect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 104 · function

```
const key_type & pxr_tsl::robin_set::KeySelect::operator ()(const Key & key) const
```

Границы Ctags · строки 104–104

```
104 Возвращает key
```

<a id="sym-762362"></a>

## pxr_tsl::robin_set::KeySelect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 106 · function

```
key_type & pxr_tsl::robin_set::KeySelect::operator ()(Key & key)
```

Границы Ctags · строки 106–106

```
106 Возвращает key
```

<a id="sym-762363"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 130 · function

```
pxr_tsl::robin_set::robin_set()
```

AST · строки 130–130

```
130 Инициализирует — : robin_set(ht::DEFAULT_INIT_BUCKETS_SIZE)
130 Пустое тело функции.
```

<a id="sym-762364"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 132 · function

```
pxr_tsl::robin_set::robin_set(size_type bucket_count,const Hash & hash=Hash (),const KeyEqual & equal=KeyEqual (),const Allocator & alloc=Allocator ())
```

AST · строки 132–135

```
135 Инициализирует — : m_ht(bucket_count, hash, equal, alloc)
135 Пустое тело функции.
```

<a id="sym-762365"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 137 · function

```
pxr_tsl::robin_set::robin_set(size_type bucket_count,const Allocator & alloc)
```

AST · строки 137–138

```
138 Инициализирует — : robin_set(bucket_count, Hash(), KeyEqual(), alloc)
138 Пустое тело функции.
```

<a id="sym-762366"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 140 · function

```
pxr_tsl::robin_set::robin_set(size_type bucket_count,const Hash & hash,const Allocator & alloc)
```

AST · строки 140–141

```
141 Инициализирует — : robin_set(bucket_count, hash, KeyEqual(), alloc)
141 Пустое тело функции.
```

<a id="sym-762367"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 143 · function

```
pxr_tsl::robin_set::robin_set(const Allocator & alloc)
```

AST · строки 143–144

```
144 Инициализирует — : robin_set(ht::DEFAULT_INIT_BUCKETS_SIZE, alloc)
144 Пустое тело функции.
```

<a id="sym-762368"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 147 · function

```
pxr_tsl::robin_set::robin_set(InputIt first,InputIt last,size_type bucket_count=ht::DEFAULT_INIT_BUCKETS_SIZE,const Hash & hash=Hash (),const KeyEqual & equal=KeyEqual (),const Allocator & alloc=Allocator ())
```

AST · строки 147–153

```
151 Инициализирует — : robin_set(bucket_count, hash, equal, alloc)
152 Вызывает insert(first, last)
```

<a id="sym-762369"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 156 · function

```
pxr_tsl::robin_set::robin_set(InputIt first,InputIt last,size_type bucket_count,const Allocator & alloc)
```

AST · строки 156–158

```
158 Инициализирует — : robin_set(first, last, bucket_count, Hash(), KeyEqual(), alloc)
158 Пустое тело функции.
```

<a id="sym-762370"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 161 · function

```
pxr_tsl::robin_set::robin_set(InputIt first,InputIt last,size_type bucket_count,const Hash & hash,const Allocator & alloc)
```

AST · строки 161–163

```
163 Инициализирует — : robin_set(first, last, bucket_count, hash, KeyEqual(), alloc)
163 Пустое тело функции.
```

<a id="sym-762371"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 165 · function

```
pxr_tsl::robin_set::robin_set(std::initializer_list<value_type> init,size_type bucket_count=ht::DEFAULT_INIT_BUCKETS_SIZE,const Hash & hash=Hash (),const KeyEqual & equal=KeyEqual (),const Allocator & alloc=Allocator ())
```

AST · строки 165–169

```
169 Инициализирует — : robin_set(init.begin(), init.end(), bucket_count, hash, equal, alloc)
169 Пустое тело функции.
```

<a id="sym-762372"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 171 · function

```
pxr_tsl::robin_set::robin_set(std::initializer_list<value_type> init,size_type bucket_count,const Allocator & alloc)
```

AST · строки 171–174

```
173 Инициализирует — : robin_set(init.begin(), init.end(), bucket_count, Hash(), KeyEqual(), alloc)
174 Пустое тело функции.
```

<a id="sym-762373"></a>

## pxr_tsl::robin_set::robin_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 176 · function

```
pxr_tsl::robin_set::robin_set(std::initializer_list<value_type> init,size_type bucket_count,const Hash & hash,const Allocator & alloc)
```

AST · строки 176–179

```
178 Инициализирует — : robin_set(init.begin(), init.end(), bucket_count, hash, KeyEqual(), alloc)
179 Пустое тело функции.
```

<a id="sym-762374"></a>

## pxr_tsl::robin_set::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 181 · function

```
robin_set & pxr_tsl::robin_set::operator =(std::initializer_list<value_type> ilist)
```

Границы Ctags · строки 181–188

```
182 Вызывает m_ht.clear()
184 Вызывает m_ht.reserve(ilist.size())
185 Вызывает m_ht.insert(ilist.begin(), ilist.end())
187 Возвращает *this
```

<a id="sym-762375"></a>

## pxr_tsl::robin_set::get_allocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 190 · function

```
allocator_type pxr_tsl::robin_set::get_allocator() const
```

Возвращает результат m_ht.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает m_ht.get_allocator()
```

<a id="sym-762376"></a>

## pxr_tsl::robin_set::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 195 · function

```
iterator pxr_tsl::robin_set::begin()
```

Возвращает результат m_ht.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает m_ht.begin()
```

<a id="sym-762377"></a>

## pxr_tsl::robin_set::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 196 · function

```
const_iterator pxr_tsl::robin_set::begin() const
```

Возвращает результат m_ht.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает m_ht.begin()
```

<a id="sym-762378"></a>

## pxr_tsl::robin_set::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 197 · function

```
const_iterator pxr_tsl::robin_set::cbegin() const
```

Возвращает результат m_ht.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает m_ht.cbegin()
```

<a id="sym-762379"></a>

## pxr_tsl::robin_set::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 199 · function

```
iterator pxr_tsl::robin_set::end()
```

Возвращает результат m_ht.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает m_ht.end()
```

<a id="sym-762380"></a>

## pxr_tsl::robin_set::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 200 · function

```
const_iterator pxr_tsl::robin_set::end() const
```

Возвращает результат m_ht.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает m_ht.end()
```

<a id="sym-762381"></a>

## pxr_tsl::robin_set::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 201 · function

```
const_iterator pxr_tsl::robin_set::cend() const
```

Возвращает результат m_ht.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает m_ht.cend()
```

<a id="sym-762382"></a>

## pxr_tsl::robin_set::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 206 · function

```
bool pxr_tsl::robin_set::empty() const
```

Возвращает результат m_ht.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает m_ht.empty()
```

<a id="sym-762383"></a>

## pxr_tsl::robin_set::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 207 · function

```
size_type pxr_tsl::robin_set::size() const
```

Возвращает результат m_ht.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает m_ht.size()
```

<a id="sym-762384"></a>

## pxr_tsl::robin_set::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 208 · function

```
size_type pxr_tsl::robin_set::max_size() const
```

Возвращает результат m_ht.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает m_ht.max_size()
```

<a id="sym-762385"></a>

## pxr_tsl::robin_set::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 213 · function

```
void pxr_tsl::robin_set::clear()
```

Передаёт управление m_ht.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает m_ht.clear()
```

<a id="sym-762386"></a>

## pxr_tsl::robin_set::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 215 · function

```
std::pair<iterator,bool> pxr_tsl::robin_set::insert(const value_type & value)
```

Возвращает результат m_ht.insert с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–217

```
216 Возвращает m_ht.insert(value)
```

<a id="sym-762387"></a>

## pxr_tsl::robin_set::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 219 · function

```
std::pair<iterator,bool> pxr_tsl::robin_set::insert(value_type && value)
```

AST · строки 219–221

```
220 Возвращает m_ht.insert(std::move(value))
```

<a id="sym-762388"></a>

## pxr_tsl::robin_set::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 223 · function

```
iterator pxr_tsl::robin_set::insert(const_iterator hint,const value_type & value)
```

Возвращает результат m_ht.insert_hint с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает m_ht.insert_hint(hint, value)
```

<a id="sym-762389"></a>

## pxr_tsl::robin_set::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 227 · function

```
iterator pxr_tsl::robin_set::insert(const_iterator hint,value_type && value)
```

AST · строки 227–229

```
228 Возвращает m_ht.insert_hint(hint, std::move(value))
```

<a id="sym-762390"></a>

## pxr_tsl::robin_set::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 232 · function

```
void pxr_tsl::robin_set::insert(InputIt first,InputIt last)
```

Передаёт управление m_ht.insert с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 232–234

```
233 Вызывает m_ht.insert(first, last)
```

<a id="sym-762391"></a>

## pxr_tsl::robin_set::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 236 · function

```
void pxr_tsl::robin_set::insert(std::initializer_list<value_type> ilist)
```

AST · строки 236–238

```
237 Вызывает m_ht.insert(ilist.begin(), ilist.end())
```

<a id="sym-762392"></a>

## pxr_tsl::robin_set::emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 248 · function

```
std::pair<iterator,bool> pxr_tsl::robin_set::emplace(Args &&...args)
```

AST · строки 248–250

```
249 Возвращает m_ht.emplace(std::forward<Args>(args)...)
```

<a id="sym-762393"></a>

## pxr_tsl::robin_set::emplace_hint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 260 · function

```
iterator pxr_tsl::robin_set::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 260–262

```
261 Возвращает m_ht.emplace_hint(hint, std::forward<Args>(args)...)
```

<a id="sym-762394"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 264 · function

```
iterator pxr_tsl::robin_set::erase(iterator pos)
```

Возвращает результат m_ht.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает m_ht.erase(pos)
```

<a id="sym-762395"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 265 · function

```
iterator pxr_tsl::robin_set::erase(const_iterator pos)
```

Возвращает результат m_ht.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает m_ht.erase(pos)
```

<a id="sym-762396"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 266 · function

```
iterator pxr_tsl::robin_set::erase(const_iterator first,const_iterator last)
```

Возвращает результат m_ht.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–268

```
267 Возвращает m_ht.erase(first, last)
```

<a id="sym-762397"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 269 · function

```
size_type pxr_tsl::robin_set::erase(const key_type & key)
```

Возвращает результат m_ht.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает m_ht.erase(key)
```

<a id="sym-762398"></a>

## pxr_tsl::robin_set::erase_fast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 277 · function

```
void pxr_tsl::robin_set::erase_fast(iterator pos)
```

Возвращает результат m_ht.erase_fast с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает m_ht.erase_fast(pos)
```

<a id="sym-762399"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 284 · function

```
size_type pxr_tsl::robin_set::erase(const key_type & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.erase с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает m_ht.erase(key, precalculated_hash)
```

<a id="sym-762400"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 296 · function

```
size_type pxr_tsl::robin_set::erase(const K & key)
```

Возвращает результат m_ht.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–298

```
297 Возвращает m_ht.erase(key)
```

<a id="sym-762401"></a>

## pxr_tsl::robin_set::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 310 · function

```
size_type pxr_tsl::robin_set::erase(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.erase с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–312

```
311 Возвращает m_ht.erase(key, precalculated_hash)
```

<a id="sym-762402"></a>

## pxr_tsl::robin_set::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 314 · function

```
void pxr_tsl::robin_set::swap(robin_set & other)
```

Передаёт управление other.m_ht.swap с аргументами m_ht. Сам вызов записан как отдельная инструкция.

AST · строки 314–314

```
314 Вызывает other.m_ht.swap(m_ht)
```

<a id="sym-762403"></a>

## pxr_tsl::robin_set::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 319 · function

```
size_type pxr_tsl::robin_set::count(const Key & key) const
```

Возвращает результат m_ht.count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает m_ht.count(key)
```

<a id="sym-762404"></a>

## pxr_tsl::robin_set::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 326 · function

```
size_type pxr_tsl::robin_set::count(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.count с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–328

```
327 Возвращает m_ht.count(key, precalculated_hash)
```

<a id="sym-762405"></a>

## pxr_tsl::robin_set::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 338 · function

```
size_type pxr_tsl::robin_set::count(const K & key) const
```

Возвращает результат m_ht.count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–340

```
339 Возвращает m_ht.count(key)
```

<a id="sym-762406"></a>

## pxr_tsl::robin_set::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 352 · function

```
size_type pxr_tsl::robin_set::count(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.count с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–354

```
353 Возвращает m_ht.count(key, precalculated_hash)
```

<a id="sym-762407"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 356 · function

```
iterator pxr_tsl::robin_set::find(const Key & key)
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает m_ht.find(key)
```

<a id="sym-762408"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 363 · function

```
iterator pxr_tsl::robin_set::find(const Key & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762409"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 367 · function

```
const_iterator pxr_tsl::robin_set::find(const Key & key) const
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает m_ht.find(key)
```

<a id="sym-762410"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 372 · function

```
const_iterator pxr_tsl::robin_set::find(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–374

```
373 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762411"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 384 · function

```
iterator pxr_tsl::robin_set::find(const K & key)
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–386

```
385 Возвращает m_ht.find(key)
```

<a id="sym-762412"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 398 · function

```
iterator pxr_tsl::robin_set::find(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–400

```
399 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762413"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 408 · function

```
const_iterator pxr_tsl::robin_set::find(const K & key) const
```

Возвращает результат m_ht.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–410

```
409 Возвращает m_ht.find(key)
```

<a id="sym-762414"></a>

## pxr_tsl::robin_set::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 422 · function

```
const_iterator pxr_tsl::robin_set::find(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.find с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–424

```
423 Возвращает m_ht.find(key, precalculated_hash)
```

<a id="sym-762415"></a>

## pxr_tsl::robin_set::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 426 · function

```
bool pxr_tsl::robin_set::contains(const Key & key) const
```

Возвращает результат m_ht.contains с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает m_ht.contains(key)
```

<a id="sym-762416"></a>

## pxr_tsl::robin_set::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 433 · function

```
bool pxr_tsl::robin_set::contains(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.contains с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–435

```
434 Возвращает m_ht.contains(key, precalculated_hash)
```

<a id="sym-762417"></a>

## pxr_tsl::robin_set::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 445 · function

```
bool pxr_tsl::robin_set::contains(const K & key) const
```

Возвращает результат m_ht.contains с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–447

```
446 Возвращает m_ht.contains(key)
```

<a id="sym-762418"></a>

## pxr_tsl::robin_set::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 459 · function

```
bool pxr_tsl::robin_set::contains(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.contains с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–461

```
460 Возвращает m_ht.contains(key, precalculated_hash)
```

<a id="sym-762419"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 463 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_set::equal_range(const Key & key)
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–465

```
464 Возвращает m_ht.equal_range(key)
```

<a id="sym-762420"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 472 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_set::equal_range(const Key & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762421"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 477 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_set::equal_range(const Key & key) const
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–479

```
478 Возвращает m_ht.equal_range(key)
```

<a id="sym-762422"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 484 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_set::equal_range(const Key & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762423"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 497 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_set::equal_range(const K & key)
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–499

```
498 Возвращает m_ht.equal_range(key)
```

<a id="sym-762424"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 511 · function

```
std::pair<iterator,iterator> pxr_tsl::robin_set::equal_range(const K & key,std::size_t precalculated_hash)
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762425"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 522 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_set::equal_range(const K & key) const
```

Возвращает результат m_ht.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–524

```
523 Возвращает m_ht.equal_range(key)
```

<a id="sym-762426"></a>

## pxr_tsl::robin_set::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 532 · function

```
std::pair<const_iterator,const_iterator> pxr_tsl::robin_set::equal_range(const K & key,std::size_t precalculated_hash) const
```

Возвращает результат m_ht.equal_range с аргументами key, precalculated_hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает m_ht.equal_range(key, precalculated_hash)
```

<a id="sym-762427"></a>

## pxr_tsl::robin_set::bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 540 · function

```
size_type pxr_tsl::robin_set::bucket_count() const
```

Возвращает результат m_ht.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает m_ht.bucket_count()
```

<a id="sym-762428"></a>

## pxr_tsl::robin_set::max_bucket_count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 541 · function

```
size_type pxr_tsl::robin_set::max_bucket_count() const
```

Возвращает результат m_ht.max_bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает m_ht.max_bucket_count()
```

<a id="sym-762429"></a>

## pxr_tsl::robin_set::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 546 · function

```
float pxr_tsl::robin_set::load_factor() const
```

Возвращает результат m_ht.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–546

```
546 Возвращает m_ht.load_factor()
```

<a id="sym-762430"></a>

## pxr_tsl::robin_set::min_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 548 · function

```
float pxr_tsl::robin_set::min_load_factor() const
```

Возвращает результат m_ht.min_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает m_ht.min_load_factor()
```

<a id="sym-762431"></a>

## pxr_tsl::robin_set::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 549 · function

```
float pxr_tsl::robin_set::max_load_factor() const
```

Возвращает результат m_ht.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает m_ht.max_load_factor()
```

<a id="sym-762432"></a>

## pxr_tsl::robin_set::min_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 560 · function

```
void pxr_tsl::robin_set::min_load_factor(float ml)
```

Передаёт управление m_ht.min_load_factor с аргументами ml. Сам вызов записан как отдельная инструкция.

AST · строки 560–560

```
560 Вызывает m_ht.min_load_factor(ml)
```

<a id="sym-762433"></a>

## pxr_tsl::robin_set::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 561 · function

```
void pxr_tsl::robin_set::max_load_factor(float ml)
```

Передаёт управление m_ht.max_load_factor с аргументами ml. Сам вызов записан как отдельная инструкция.

AST · строки 561–561

```
561 Вызывает m_ht.max_load_factor(ml)
```

<a id="sym-762434"></a>

## pxr_tsl::robin_set::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 563 · function

```
void pxr_tsl::robin_set::rehash(size_type count_)
```

Передаёт управление m_ht.rehash с аргументами count_. Сам вызов записан как отдельная инструкция.

AST · строки 563–563

```
563 Вызывает m_ht.rehash(count_)
```

<a id="sym-762435"></a>

## pxr_tsl::robin_set::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 564 · function

```
void pxr_tsl::robin_set::reserve(size_type count_)
```

Передаёт управление m_ht.reserve с аргументами count_. Сам вызов записан как отдельная инструкция.

AST · строки 564–564

```
564 Вызывает m_ht.reserve(count_)
```

<a id="sym-762436"></a>

## pxr_tsl::robin_set::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 569 · function

```
hasher pxr_tsl::robin_set::hash_function() const
```

Возвращает результат m_ht.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает m_ht.hash_function()
```

<a id="sym-762437"></a>

## pxr_tsl::robin_set::key_eq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 570 · function

```
key_equal pxr_tsl::robin_set::key_eq() const
```

Возвращает результат m_ht.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–570

```
570 Возвращает m_ht.key_eq()
```

<a id="sym-762438"></a>

## pxr_tsl::robin_set::mutable_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 579 · function

```
iterator pxr_tsl::robin_set::mutable_iterator(const_iterator pos)
```

Возвращает результат m_ht.mutable_iterator с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–581

```
580 Возвращает m_ht.mutable_iterator(pos)
```

<a id="sym-762439"></a>

## pxr_tsl::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 583 · function

```
bool pxr_tsl::operator ==(const robin_set & lhs,const robin_set & rhs)
```

AST · строки 583–596

```
584 Если (lhs.size() != rhs.size())
585   Возвращает false
588 Перебор — for (const auto& element_lhs : lhs)
589   Объявляет — const auto it_element_rhs = rhs.find(element_lhs);
590   Если (it_element_rhs == rhs.cend())
591     Возвращает false
595 Возвращает true
```

<a id="sym-762440"></a>

## pxr_tsl::robin_set::serialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 612 · function

```
void pxr_tsl::robin_set::serialize(Serializer & serializer) const
```

Передаёт управление m_ht.serialize с аргументами serializer. Сам вызов записан как отдельная инструкция.

AST · строки 612–614

```
613 Вызывает m_ht.serialize(serializer)
```

<a id="sym-762441"></a>

## pxr_tsl::robin_set::deserialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 643 · function

```
robin_set pxr_tsl::robin_set::deserialize(Deserializer & deserializer,bool hash_compatible=false)
```

AST · строки 643–649

```
645 Объявляет — robin_set set(0);
646 Вызывает set.m_ht.deserialize(deserializer, hash_compatible)
648 Возвращает set
```

<a id="sym-762442"></a>

## pxr_tsl::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 651 · function

```
bool pxr_tsl::operator !=(const robin_set & lhs,const robin_set & rhs)
```

AST · строки 651–653

```
652 Возвращает !operator==(lhs, rhs)
```

<a id="sym-762443"></a>

## pxr_tsl::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrTslRobinMap/robin_set.h, строка 655 · function

```
void pxr_tsl::swap(robin_set & lhs,robin_set & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 655–655

```
655 Вызывает lhs.swap(rhs)
```

<a id="sym-762444"></a>

## TfPyAnnotatedBoolResult::TfPyAnnotatedBoolResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 26 · function

```
TfPyAnnotatedBoolResult::TfPyAnnotatedBoolResult()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-762445"></a>

## TfPyAnnotatedBoolResult::TfPyAnnotatedBoolResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 28 · function

```
TfPyAnnotatedBoolResult::TfPyAnnotatedBoolResult(bool val,Annotation const & annotation)
```

AST · строки 28–29

```
28 Инициализирует — : _val(val), _annotation(annotation)
29 Пустое тело функции.
```

<a id="sym-762446"></a>

## TfPyAnnotatedBoolResult::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 31 · function

```
bool TfPyAnnotatedBoolResult::GetValue() const
```

AST · строки 31–33

```
32 Возвращает _val
```

<a id="sym-762447"></a>

## TfPyAnnotatedBoolResult::GetAnnotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 35 · function

```
Annotation const & TfPyAnnotatedBoolResult::GetAnnotation() const
```

Границы Ctags · строки 35–37

```
36 Возвращает _annotation
```

<a id="sym-762448"></a>

## TfPyAnnotatedBoolResult::GetRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 39 · function

```
std::string TfPyAnnotatedBoolResult::GetRepr() const
```

AST · строки 39–42

```
40 Возвращает GetValue() ? "True" : "(False, " + TfPyRepr(GetAnnotation()) + ")"
```

<a id="sym-762449"></a>

## TfPyAnnotatedBoolResult::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 45 · function

```
bool TfPyAnnotatedBoolResult::operator ==(bool rhs) const
```

Результат определяет оператор == для левого операнда _val и правого операнда rhs.

AST · строки 45–47

```
46 Возвращает _val == rhs
```

<a id="sym-762450"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 49 · function

```
bool operator ==(bool lhs,const TfPyAnnotatedBoolResult & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 49–51

```
50 Возвращает rhs == lhs
```

<a id="sym-762451"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 53 · function

```
bool operator !=(const TfPyAnnotatedBoolResult & lhs,bool rhs)
```

AST · строки 53–55

```
54 Возвращает !(lhs == rhs)
```

<a id="sym-762452"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 57 · function

```
bool operator !=(bool lhs,const TfPyAnnotatedBoolResult & rhs)
```

AST · строки 57–59

```
58 Возвращает !(lhs == rhs)
```

<a id="sym-762453"></a>

## TfPyAnnotatedBoolResult::Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 63 · function

```
pxr_boost::python::class_<Derived> TfPyAnnotatedBoolResult::Wrap(char const * name,char const * annotationName)
```

AST · строки 63–92

```
64 Операция — typedef TfPyAnnotatedBoolResult<Annotation> This;
65 Объявляет — using namespace pxr_boost::python;
66 Объявляет — TfPyLock lock;
67 Возвращает class_<Derived>(name, init<bool, Annotation>()) .def("__bool__", &Derived::GetValue) .def("__repr__", &Derived::GetRepr) .def(self == bool()) .def(self != bool()) .def(bool() == self) .def(bool() != self) // Use a helper function. We'd like to def_readonly the
            // _annotation member but there are two problems with that.
            // First, we can't control the return_value_policy and if the // Annotation type has a custom to-Python converter then the // def_readonly return_value_policy of return_internal_reference // won't work since the object needs conversion.  Second, if we
            // try to use GetAnnotation() with add_property then we'll get // a failure at runtime because Python has a Derived but // GetAnnotation takes a TfPyAnnotatedBoolResult<Annotation> // and boost python doesn't know the former is-a latter because // TfPyAnnotatedBoolResult<Annotation> is not wrapped. // // So we provide a templated static method that takes a Derived // and returns Annotation by value. We can add_property that // with no problem. .add_property(annotationName, &This::_GetAnnotation<Derived>) .def("__getitem__", &This::_GetItem<Derived>)
```

<a id="sym-762454"></a>

## TfPyAnnotatedBoolResult::_GetAnnotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 99 · function

```
Annotation TfPyAnnotatedBoolResult::_GetAnnotation(const Derived & x)
```

Возвращает результат x.GetAnnotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает x.GetAnnotation()
```

<a id="sym-762455"></a>

## TfPyAnnotatedBoolResult::_GetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 105 · function

```
pxr_boost::python::object TfPyAnnotatedBoolResult::_GetItem(const Derived & x,int i)
```

AST · строки 105–118

```
107 Если (i == 0)
108   Возвращает pxr_boost::python::object(x._val)
110 Если (i == 1)
111   Возвращает pxr_boost::python::object(x._annotation)
114 Вызывает PyErr_SetString(PyExc_IndexError, "Index must be 0 or 1.")
115 Вызывает pxr_boost::python::throw_error_already_set()
117 Возвращает pxr_boost::python::object()
```

<a id="sym-762456"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 128 · function

```
bool operator ==(bool lhs,TfPyAnnotatedBoolResult<Annotation> & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 128–131

```
130 Возвращает rhs == lhs
```

<a id="sym-762457"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyAnnotatedBoolResult.h, строка 135 · function

```
bool operator !=(bool lhs,TfPyAnnotatedBoolResult<Annotation> & rhs)
```

Результат определяет оператор != для левого операнда rhs и правого операнда lhs.

AST · строки 135–138

```
137 Возвращает rhs != lhs
```

<a id="sym-762458"></a>

## TfPyArg::TfPyArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyArg.h, строка 32 · function

```
TfPyArg::TfPyArg(const std::string & name,const std::string & typeDoc=std::string (),const std::string & defaultValueDoc=std::string ())
```

AST · строки 32–36

```
35 Инициализирует — : _name(name), _typeDoc(typeDoc), _defaultValueDoc(defaultValueDoc)
36 Пустое тело функции.
```

<a id="sym-762459"></a>

## TfPyArg::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyArg.h, строка 39 · function

```
const std::string & TfPyArg::GetName() const
```

Границы Ctags · строки 39–40

```
40 Возвращает _name
```

<a id="sym-762460"></a>

## TfPyArg::GetDefaultValueDoc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyArg.h, строка 43 · function

```
const std::string & TfPyArg::GetDefaultValueDoc() const
```

Границы Ctags · строки 43–44

```
44 Возвращает _defaultValueDoc
```

<a id="sym-762461"></a>

## TfPyArg::GetTypeDoc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyArg.h, строка 47 · function

```
const std::string & TfPyArg::GetTypeDoc() const
```

Границы Ctags · строки 47–48

```
48 Возвращает _typeDoc
```

<a id="sym-762462"></a>

## TfPyProcessOptionalArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyArg.h, строка 71 · prototype

```
TF_API std::pair<pxr_boost::python::tuple,pxr_boost::python::dict> TfPyProcessOptionalArgs(const pxr_boost::python::tuple & args,const pxr_boost::python::dict & kwargs,const TfPyArgs & expectedArgs,bool allowExtraArgs=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-762463"></a>

## TfPyCreateFunctionDocString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyArg.h, строка 81 · prototype

```
TF_API std::string TfPyCreateFunctionDocString(const std::string & functionName,const TfPyArgs & requiredArguments=TfPyArgs (),const TfPyArgs & optionalArguments=TfPyArgs (),const std::string & description=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762464"></a>

## TfPyCall::TfPyCall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyCall.h, строка 44 · function

```
TfPyCall::TfPyCall(TfPyObjWrapper const & c)
```

AST · строки 44–44

```
44 Инициализирует — : _callable(c)
44 Пустое тело функции.
```

<a id="sym-762465"></a>

## TfPyCall::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyCall.h, строка 47 · prototype

```
Return TfPyCall::operator ()(Args...args)
```

[Разбор связанной реализации](symbols-0763.md#sym-762466)

<a id="sym-762466"></a>

## TfPyCall::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyCall.h, строка 56 · function

```
Return TfPyCall::operator ()(Args...args)
```

AST · строки 56–71

```
58 Объявляет — TfPyLock pyLock;
60 Если (!PyErr_Occurred())
61   Защищённый блок — try
62     Возвращает pxr_boost::python::call<Return> (_callable.ptr(), args...)
64     Обработчик исключения — catch (pxr_boost::python::error_already_set const &)
66       Вызывает TfPyConvertPythonExceptionToTfErrors()
67       Вызывает PyErr_Clear()
70 Возвращает Return()
```

<a id="sym-762467"></a>

## Tf_PyClassMethod::_TfPyClassMethod::_TfPyClassMethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyClassMethod.h, строка 31 · function

```
Tf_PyClassMethod::_TfPyClassMethod::_TfPyClassMethod(const std::string & methodName)
```

AST · строки 31–32

```
31 Инициализирует — : _methodName(methodName)
32 Пустое тело функции.
```

<a id="sym-762468"></a>

## Tf_PyClassMethod::_TfPyClassMethod::_TfPyClassMethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyClassMethod.h, строка 33 · function

```
Tf_PyClassMethod::_TfPyClassMethod::_TfPyClassMethod(const char * methodName)
```

AST · строки 33–34

```
33 Инициализирует — : _methodName(methodName)
34 Пустое тело функции.
```

<a id="sym-762469"></a>

## Tf_PyClassMethod::_TfPyClassMethod::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyClassMethod.h, строка 37 · function

```
void Tf_PyClassMethod::_TfPyClassMethod::visit(CLS & c) const
```

AST · строки 37–46

```
39 Объявляет — PyTypeObject* self = downcast<PyTypeObject>( c.ptr() );
40 Объявляет — dict d((handle<>(borrowed(self->tp_dict))));
42 Объявляет — object method(d[_methodName]);
44 Записывает в c.attr(_methodName.c_str()) значение object( handle<>( PyClassMethod_New((_CallableCheck)(method.ptr()) )))
```

<a id="sym-762470"></a>

## Tf_PyClassMethod::_TfPyClassMethod::_CallableCheck

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyClassMethod.h, строка 50 · function

```
PyObject * Tf_PyClassMethod::_TfPyClassMethod::_CallableCheck(PyObject * callable) const
```

AST · строки 50–62

```
52 Если (PyCallable_Check(expect_non_null(callable)))
53   Возвращает callable
55 Вызывает PyErr_Format( PyExc_TypeError, "classmethod expects callable object; got an object of type %s, " "which is not callable", callable->ob_type->tp_name)
60 Вызывает throw_error_already_set()
61 Возвращает 0
```

<a id="sym-762471"></a>

## TfPySequenceToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 47 · function

```
PyObject * TfPySequenceToPython::convert(ContainerType const & c)
```

AST · строки 47–54

```
49 Объявляет — pxr_boost::python::list result;
50 Вложенное определение — TF_FOR_ALL(i, c) {
53 Возвращает pxr_boost::python::incref(result.ptr())
```

<a id="sym-762472"></a>

## TfPySequenceToPythonSet::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 61 · function

```
PyObject * TfPySequenceToPythonSet::convert(ContainerType const & c)
```

AST · строки 61–68

```
63 Объявляет — PyObject* result = PySet_New(nullptr);
64 Перебор — for (const auto &elem : c)
65   Вызывает PySet_Add(result, pxr_boost::python::object(elem).ptr())
67 Возвращает result
```

<a id="sym-762473"></a>

## TfPyMapToPythonDict::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 74 · function

```
PyObject * TfPyMapToPythonDict::convert(ContainerType const & c)
```

AST · строки 74–77

```
76 Возвращает pxr_boost::python::incref(TfPyCopyMapToDictionary(c).ptr())
```

<a id="sym-762474"></a>

## TfPyContainerConversions::to_tuple::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 85 · function

```
PyObject * TfPyContainerConversions::to_tuple::convert(ContainerType const & a)
```

AST · строки 85–93

```
87 Объявляет — pxr_boost::python::list result;
88 Операция — typedef typename ContainerType::const_iterator const_iter;
89 Цикл — for(const_iter p=a.begin();p!=a.end();p++)
90   Вызывает result.append(pxr_boost::python::object(*p))
92 Возвращает pxr_boost::python::incref(pxr_boost::python::tuple(result).ptr())
```

<a id="sym-762475"></a>

## TfPyContainerConversions::to_tuple::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 98 · function

```
PyObject * TfPyContainerConversions::to_tuple::convert(std::pair<First,Second> const & a)
```

AST · строки 98–103

```
100 Объявляет — pxr_boost::python::tuple result = pxr_boost::python::make_tuple(a.first, a.second);
102 Возвращает pxr_boost::python::incref(result.ptr())
```

<a id="sym-762476"></a>

## TfPyContainerConversions::to_tuple::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 108 · function

```
PyObject * TfPyContainerConversions::to_tuple::convert(std::tuple<T...> const & a)
```

AST · строки 108–116

```
110 Возвращает std::apply( [](T const&... v) { pxr_boost::python::tuple result = pxr_boost::python::make_tuple(v...); return pxr_boost::python::incref(result.ptr()); }, a)
```

<a id="sym-762477"></a>

## TfPyContainerConversions::to_tuple::convert::__anonde3009ac0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 111 · function

```
TfPyContainerConversions::to_tuple::convert::__anonde3009ac0102(T const&... v)
```

Лямбда AST · строки 111–115

```
111 Захват лямбды — []
112 Объявляет — pxr_boost::python::tuple result = pxr_boost::python::make_tuple(v...);
114 Возвращает pxr_boost::python::incref(result.ptr())
```

<a id="sym-762478"></a>

## TfPyContainerConversions::default_policy::check_convertibility_per_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 121 · function

```
bool TfPyContainerConversions::default_policy::check_convertibility_per_element()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-762479"></a>

## TfPyContainerConversions::default_policy::check_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 124 · function

```
bool TfPyContainerConversions::default_policy::check_size(ContainerType *,std::size_t sz)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–127

```
126 Возвращает true
```

<a id="sym-762480"></a>

## TfPyContainerConversions::default_policy::assert_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 130 · function

```
void TfPyContainerConversions::default_policy::assert_size(ContainerType *,std::size_t sz)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-762481"></a>

## TfPyContainerConversions::default_policy::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 133 · function

```
void TfPyContainerConversions::default_policy::reserve(ContainerType & a,std::size_t sz)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-762482"></a>

## TfPyContainerConversions::fixed_size_policy::check_convertibility_per_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 138 · function

```
bool TfPyContainerConversions::fixed_size_policy::check_convertibility_per_element()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–138

```
138 Возвращает true
```

<a id="sym-762483"></a>

## TfPyContainerConversions::fixed_size_policy::check_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 141 · function

```
bool TfPyContainerConversions::fixed_size_policy::check_size(ContainerType *,std::size_t sz)
```

AST · строки 141–144

```
143 Возвращает ContainerType::size() == sz
```

<a id="sym-762484"></a>

## TfPyContainerConversions::fixed_size_policy::assert_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 147 · function

```
void TfPyContainerConversions::fixed_size_policy::assert_size(ContainerType * c,std::size_t sz)
```

AST · строки 147–154

```
149 Если (!check_size(c, sz))
150   Вызывает PyErr_SetString(PyExc_RuntimeError, "Insufficient elements for fixed-size array.")
152   Вызывает pxr_boost::python::throw_error_already_set()
```

<a id="sym-762485"></a>

## TfPyContainerConversions::fixed_size_policy::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 157 · function

```
void TfPyContainerConversions::fixed_size_policy::reserve(ContainerType & a,std::size_t sz)
```

AST · строки 157–164

```
159 Если (sz > ContainerType::size())
160   Вызывает PyErr_SetString(PyExc_RuntimeError, "Too many elements for fixed-size array.")
162   Вызывает pxr_boost::python::throw_error_already_set()
```

<a id="sym-762486"></a>

## TfPyContainerConversions::fixed_size_policy::set_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 167 · function

```
void TfPyContainerConversions::fixed_size_policy::set_value(ContainerType & a,std::size_t i,ValueType const & v)
```

AST · строки 167–171

```
169 Вызывает reserve(a, i+1)
170 Записывает в a[i] значение v
```

<a id="sym-762487"></a>

## TfPyContainerConversions::variable_capacity_policy::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 177 · function

```
void TfPyContainerConversions::variable_capacity_policy::reserve(ContainerType & a,std::size_t sz)
```

Передаёт управление a.reserve с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает a.reserve(sz)
```

<a id="sym-762488"></a>

## TfPyContainerConversions::variable_capacity_policy::set_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 183 · function

```
void TfPyContainerConversions::variable_capacity_policy::set_value(ContainerType & a,std::size_t i,ValueType const & v)
```

AST · строки 183–187

```
185 Вызывает TF_AXIOM(a.size() == i)
186 Вызывает a.push_back(v)
```

<a id="sym-762489"></a>

## TfPyContainerConversions::variable_capacity_all_items_convertible_policy::check_convertibility_per_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 192 · function

```
bool TfPyContainerConversions::variable_capacity_all_items_convertible_policy::check_convertibility_per_element()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–192

```
192 Возвращает true
```

<a id="sym-762490"></a>

## TfPyContainerConversions::fixed_capacity_policy::check_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 198 · function

```
bool TfPyContainerConversions::fixed_capacity_policy::check_size(ContainerType *,std::size_t sz)
```

AST · строки 198–201

```
200 Возвращает ContainerType::max_size() >= sz
```

<a id="sym-762491"></a>

## TfPyContainerConversions::linked_list_policy::set_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 207 · function

```
void TfPyContainerConversions::linked_list_policy::set_value(ContainerType & a,std::size_t i,ValueType const & v)
```

Передаёт управление a.push_back с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает a.push_back(v)
```

<a id="sym-762492"></a>

## TfPyContainerConversions::set_policy::set_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 216 · function

```
void TfPyContainerConversions::set_policy::set_value(ContainerType & a,std::size_t i,ValueType const & v)
```

Передаёт управление a.insert с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает a.insert(v)
```

<a id="sym-762493"></a>

## TfPyContainerConversions::from_python_sequence::from_python_sequence

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 227 · function

```
TfPyContainerConversions::from_python_sequence::from_python_sequence()
```

AST · строки 227–233

```
229 Вызывает pxr_boost::python::converter::registry::push_back( &convertible, &construct, pxr_boost::python::type_id<ContainerType>())
```

<a id="sym-762494"></a>

## TfPyContainerConversions::from_python_sequence::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 235 · function

```
void * TfPyContainerConversions::from_python_sequence::convertible(PyObject * obj_ptr)
```

AST · строки 235–273

```
237 Если (!( PyList_Check(obj_ptr) || PyTuple_Check(obj_ptr) || PySet_Check(obj_ptr) || PyFrozenSet_Check(obj_ptr) || PyIter_Check(obj_ptr) || PyRange_Check(obj_ptr) || ( !PyBytes_Check(obj_ptr) && !PyUnicode_Check(obj_ptr) && ( Py_TYPE(obj_ptr) == 0 || Py_TYPE(Py_TYPE(obj_ptr)) == 0 || Py_TYPE(Py_TYPE(obj_ptr))->tp_name == 0 || std::strcmp( Py_TYPE(Py_TYPE(obj_ptr))->tp_name, "Boost.Python.class") != 0) && PyObject_HasAttrString(obj_ptr, "__len__") && PyObject_HasAttrString(obj_ptr, "__getitem__"))))
252   Возвращает 0
253 Объявляет — pxr_boost::python::handle<> obj_iter( pxr_boost::python::allow_null(PyObject_GetIter(obj_ptr)));
255 Если (!obj_iter.get())
256   Вызывает PyErr_Clear()
257   Возвращает 0
259 Если (ConversionPolicy::check_convertibility_per_element())
260   Объявляет — Py_ssize_t obj_size = PyObject_Length(obj_ptr);
261   Если (obj_size < 0)
262     Вызывает PyErr_Clear()
263     Возвращает 0
265   Если (!ConversionPolicy::check_size( (ContainerType*)nullptr, obj_size))
266     Возвращает 0
267   Объявляет — bool is_range = PyRange_Check(obj_ptr);
268   Объявляет — std::size_t i=0;
269   Если (!all_elements_convertible(obj_iter, is_range, i))
269     Возвращает 0
270   Если (!is_range)
270     Вызывает assert(i == (std::size_t)obj_size)
272 Возвращает obj_ptr
```

<a id="sym-762495"></a>

## TfPyContainerConversions::from_python_sequence::all_elements_convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 278 · function

```
bool TfPyContainerConversions::from_python_sequence::all_elements_convertible(pxr_boost::python::handle<> & obj_iter,bool is_range,std::size_t & i)
```

AST · строки 278–298

```
283 Цикл — for(;;i++)
284   Объявляет — pxr_boost::python::handle<> py_elem_hdl( pxr_boost::python::allow_null(PyIter_Next(obj_iter.get())));
286   Если (PyErr_Occurred())
287     Вызывает PyErr_Clear()
288     Возвращает false
290   Если (!py_elem_hdl.get())
290     Выходит из ближайшего цикла или switch — break;
291   Объявляет — pxr_boost::python::object py_elem_obj(py_elem_hdl);
292   Объявляет — pxr_boost::python::extract<container_element_type> elem_proxy(py_elem_obj);
294   Если (!elem_proxy.check())
294     Возвращает false
295   Если (is_range)
295     Выходит из ближайшего цикла или switch — break;
297 Возвращает true
```

<a id="sym-762496"></a>

## TfPyContainerConversions::from_python_sequence::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 300 · function

```
void TfPyContainerConversions::from_python_sequence::construct(PyObject * obj_ptr,pxr_boost::python::converter::rvalue_from_python_stage1_data * data)
```

AST · строки 300–322

```
304 Объявляет — pxr_boost::python::handle<> obj_iter(PyObject_GetIter(obj_ptr));
305 Объявляет — void* storage = ( (pxr_boost::python::converter::rvalue_from_python_storage<ContainerType>*) data)->storage.bytes;
308 Операция — new (storage) ContainerType()
309 Записывает в data->convertible значение storage
310 Объявляет — ContainerType& result = *((ContainerType*)storage);
311 Объявляет — std::size_t i=0;
312 Цикл — for(;;i++)
313   Объявляет — pxr_boost::python::handle<> py_elem_hdl( pxr_boost::python::allow_null(PyIter_Next(obj_iter.get())));
315   Если (PyErr_Occurred())
315     Вызывает pxr_boost::python::throw_error_already_set()
316   Если (!py_elem_hdl.get())
316     Выходит из ближайшего цикла или switch — break;
317   Объявляет — pxr_boost::python::object py_elem_obj(py_elem_hdl);
318   Объявляет — pxr_boost::python::extract<container_element_type> elem_proxy(py_elem_obj);
319   Вызывает ConversionPolicy::set_value(result, i, elem_proxy())
321 Вызывает ConversionPolicy::assert_size((ContainerType*)nullptr, i)
```

<a id="sym-762497"></a>

## TfPyContainerConversions::from_python_tuple_impl::from_python_tuple_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 331 · function

```
TfPyContainerConversions::from_python_tuple_impl::from_python_tuple_impl()
```

AST · строки 331–337

```
333 Вызывает pxr_boost::python::converter::registry::push_back( &convertible, &construct, pxr_boost::python::type_id<TupleType>())
```

<a id="sym-762498"></a>

## TfPyContainerConversions::from_python_tuple_impl::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 339 · function

```
void * TfPyContainerConversions::from_python_tuple_impl::convertible(PyObject * obj_ptr)
```

AST · строки 339–349

```
341 Если (!PyTuple_Check(obj_ptr) || PyTuple_Size(obj_ptr) != sizeof...(T))
342   Возвращает 0
344 Если ((!pxr_boost::python::extract<T>( PyTuple_GetItem(obj_ptr, I)).check() || ...))
346   Возвращает 0
348 Возвращает obj_ptr
```

<a id="sym-762499"></a>

## TfPyContainerConversions::from_python_tuple_impl::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 351 · function

```
void TfPyContainerConversions::from_python_tuple_impl::construct(PyObject * obj_ptr,pxr_boost::python::converter::rvalue_from_python_stage1_data * data)
```

AST · строки 351–361

```
355 Объявляет — void* storage = ( (pxr_boost::python::converter::rvalue_from_python_storage<TupleType>*) data)->storage.bytes;
358 Операция — new (storage) TupleType( pxr_boost::python::extract<T>(PyTuple_GetItem(obj_ptr, I))()...)
360 Записывает в data->convertible значение storage
```

<a id="sym-762500"></a>

## TfPyContainerConversions::to_tuple_mapping::to_tuple_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 387 · function

```
TfPyContainerConversions::to_tuple_mapping::to_tuple_mapping()
```

AST · строки 387–391

```
388 Вызывает pxr_boost::python::to_python_converter< ContainerType, to_tuple<ContainerType> >()
```

<a id="sym-762501"></a>

## TfPyContainerConversions::tuple_mapping::tuple_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 397 · function

```
TfPyContainerConversions::tuple_mapping::tuple_mapping()
```

AST · строки 397–401

```
398 Вызывает from_python_sequence< ContainerType, ConversionPolicy>()
```

<a id="sym-762502"></a>

## TfPyContainerConversions::tuple_mapping_fixed_size::tuple_mapping_fixed_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 407 · function

```
TfPyContainerConversions::tuple_mapping_fixed_size::tuple_mapping_fixed_size()
```

AST · строки 407–411

```
408 Вызывает tuple_mapping< ContainerType, fixed_size_policy>()
```

<a id="sym-762503"></a>

## TfPyContainerConversions::tuple_mapping_fixed_capacity::tuple_mapping_fixed_capacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 417 · function

```
TfPyContainerConversions::tuple_mapping_fixed_capacity::tuple_mapping_fixed_capacity()
```

AST · строки 417–421

```
418 Вызывает tuple_mapping< ContainerType, fixed_capacity_policy>()
```

<a id="sym-762504"></a>

## TfPyContainerConversions::tuple_mapping_variable_capacity::tuple_mapping_variable_capacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 427 · function

```
TfPyContainerConversions::tuple_mapping_variable_capacity::tuple_mapping_variable_capacity()
```

AST · строки 427–431

```
428 Вызывает tuple_mapping< ContainerType, variable_capacity_policy>()
```

<a id="sym-762505"></a>

## TfPyContainerConversions::tuple_mapping_set::tuple_mapping_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 437 · function

```
TfPyContainerConversions::tuple_mapping_set::tuple_mapping_set()
```

AST · строки 437–441

```
438 Вызывает tuple_mapping< ContainerType, set_policy>()
```

<a id="sym-762506"></a>

## TfPyContainerConversions::tuple_mapping_pair::tuple_mapping_pair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 447 · function

```
TfPyContainerConversions::tuple_mapping_pair::tuple_mapping_pair()
```

AST · строки 447–452

```
448 Вызывает pxr_boost::python::to_python_converter< ContainerType, to_tuple<ContainerType> >()
451 Вызывает from_python_tuple_pair<ContainerType>()
```

<a id="sym-762507"></a>

## TfPyRegisterStlSequencesFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyContainerConversions.h, строка 458 · function

```
void TfPyRegisterStlSequencesFromPython()
```

AST · строки 458–467

```
460 Объявляет — using namespace TfPyContainerConversions;
461 Вызывает from_python_sequence< std::vector<T>, variable_capacity_all_items_convertible_policy>()
463 Вызывает from_python_sequence< std::list<T>, variable_capacity_all_items_convertible_policy>()
465 Вызывает from_python_sequence< std::deque<T>, variable_capacity_all_items_convertible_policy>()
```

<a id="sym-762508"></a>

## Tf_PyEnumRegistry::Tf_PyEnumRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 59 · prototype

```
Tf_PyEnumRegistry::Tf_PyEnumRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-762509"></a>

## Tf_PyEnumRegistry::~Tf_PyEnumRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 60 · prototype

```
Tf_PyEnumRegistry::~Tf_PyEnumRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-762510"></a>

## Tf_PyEnumRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 65 · function

```
TF_API This & Tf_PyEnumRegistry::GetInstance()
```

Границы Ctags · строки 65–67

```
66 Возвращает TfSingleton<This>::GetInstance()
```

<a id="sym-762511"></a>

## Tf_PyEnumRegistry::RegisterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 70 · prototype

```
TF_API void Tf_PyEnumRegistry::RegisterValue(TfEnum const & e,pxr_boost::python::object const & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-762512"></a>

## Tf_PyEnumRegistry::RegisterEnumConversions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 73 · function

```
void Tf_PyEnumRegistry::RegisterEnumConversions()
```

AST · строки 73–77

```
75 Вызывает pxr_boost::python::to_python_converter<T, _EnumToPython<T> >()
76 Вызывает _EnumFromPython<T>()
```

<a id="sym-762513"></a>

## Tf_PyEnumRegistry::_ConvertEnumToPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 82 · prototype

```
TF_API PyObject * Tf_PyEnumRegistry::_ConvertEnumToPython(TfEnum const & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-762514"></a>

## Tf_PyEnumRegistry::_EnumFromPython::_EnumFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 86 · function

```
Tf_PyEnumRegistry::_EnumFromPython::_EnumFromPython()
```

AST · строки 86–89

```
87 Вызывает pxr_boost::python::converter::registry::insert (&convertible, &construct, pxr_boost::python::type_id<T>())
```

<a id="sym-762515"></a>

## Tf_PyEnumRegistry::_EnumFromPython::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 90 · function

```
void * Tf_PyEnumRegistry::_EnumFromPython::convertible(PyObject * obj)
```

AST · строки 90–103

```
91 Объявляет — TfHashMap<PyObject *, TfEnum, _ObjectHash> const &o2e = Tf_PyEnumRegistry::GetInstance()._objectsToEnums;
93 Объявляет — TfHashMap<PyObject *, TfEnum, _ObjectHash>::const_iterator i = o2e.find(obj);
98 Если (std::is_same<T, TfEnum>::value || (std::is_integral<T>::value && !std::is_enum<T>::value))
100   Возвращает i != o2e.end() ? obj : 0
101 Иначе
102   Возвращает (i != o2e.end() && i->second.IsA<T>()) ? obj : 0
```

<a id="sym-762516"></a>

## Tf_PyEnumRegistry::_EnumFromPython::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 104 · function

```
void Tf_PyEnumRegistry::_EnumFromPython::construct(PyObject * src,pxr_boost::python::converter::rvalue_from_python_stage1_data * data)
```

AST · строки 104–111

```
106 Объявляет — void *storage = ((pxr_boost::python::converter:: rvalue_from_python_storage<T> *)data)->storage.bytes;
109 Операция — new (storage) T(_GetEnumValue(src, (T *)0))
110 Записывает в data->convertible значение storage
```

<a id="sym-762517"></a>

## Tf_PyEnumRegistry::_EnumFromPython::_GetEnumValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 116 · function

```
U Tf_PyEnumRegistry::_EnumFromPython::_GetEnumValue(PyObject * src,U *)
```

AST · строки 116–119

```
117 Возвращает U(Tf_PyEnumRegistry::GetInstance()._objectsToEnums[src]. GetValueAsInt())
```

<a id="sym-762518"></a>

## Tf_PyEnumRegistry::_EnumFromPython::_GetEnumValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 120 · function

```
TfEnum Tf_PyEnumRegistry::_EnumFromPython::_GetEnumValue(PyObject * src,TfEnum *)
```

AST · строки 120–122

```
121 Возвращает Tf_PyEnumRegistry::GetInstance()._objectsToEnums[src]
```

<a id="sym-762519"></a>

## Tf_PyEnumRegistry::_EnumToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 127 · function

```
PyObject * Tf_PyEnumRegistry::_EnumToPython::convert(T t)
```

AST · строки 127–130

```
128 Возвращает Tf_PyEnumRegistry ::GetInstance()._ConvertEnumToPython(TfEnum(t))
```

<a id="sym-762520"></a>

## Tf_PyEnumRegistry::_ObjectHash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 136 · function

```
size_t Tf_PyEnumRegistry::_ObjectHash::operator ()(PyObject * o) const
```

AST · строки 136–138

```
137 Возвращает reinterpret_cast<size_t>(o)
```

<a id="sym-762521"></a>

## TF_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 146 · prototype

```
TF_API_TEMPLATE_CLASS(TfSingleton<Tf_PyEnumRegistry>)
```

[Одноимённые определения макроса](macros.md#macro-1861)

<a id="sym-762522"></a>

## Tf_PyEnumRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 150 · prototype

```
TF_API std::string Tf_PyEnumRepr(pxr_boost::python::object const & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-762523"></a>

## Tf_PyEnumWrapper::Tf_PyEnumWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 158 · function

```
Tf_PyEnumWrapper::Tf_PyEnumWrapper(std::string const & n,TfEnum const & val)
```

AST · строки 158–159

```
158 Инициализирует — : name(n), value(val)
159 Пустое тело функции.
```

<a id="sym-762524"></a>

## Tf_PyEnumWrapper::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 160 · function

```
long Tf_PyEnumWrapper::GetValue() const
```

Возвращает результат value.GetValueAsInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает value.GetValueAsInt()
```

<a id="sym-762525"></a>

## Tf_PyEnumWrapper::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 163 · function

```
std::string Tf_PyEnumWrapper::GetName() const
```

AST · строки 163–165

```
164 Возвращает name
```

<a id="sym-762526"></a>

## Tf_PyEnumWrapper::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 166 · function

```
std::string Tf_PyEnumWrapper::GetDisplayName() const
```

Возвращает результат TfEnum::GetDisplayName с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает TfEnum::GetDisplayName(value)
```

<a id="sym-762527"></a>

## Tf_PyEnumWrapper::GetFullName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 169 · function

```
std::string Tf_PyEnumWrapper::GetFullName() const
```

Возвращает результат TfEnum::GetFullName с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает TfEnum::GetFullName(value)
```

<a id="sym-762528"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 172 · function

```
bool operator ==(Tf_PyEnumWrapper const & self,long other)
```

AST · строки 172–175

```
174 Возвращает self.value.GetValueAsInt() == other
```

<a id="sym-762529"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 177 · function

```
bool operator ==(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

Результат определяет оператор == для левого операнда lhs.value и правого операнда rhs.value.

AST · строки 177–180

```
179 Возвращает lhs.value == rhs.value
```

<a id="sym-762530"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 182 · function

```
bool operator !=(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 182–185

```
184 Возвращает !(lhs == rhs)
```

<a id="sym-762531"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 187 · function

```
bool operator <(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 187–199

```
191 Если (lhs == rhs)
192   Возвращает false
194 Если (!lhs.value.IsA(rhs.value.GetType()))
195   Возвращает TfEnum::GetFullName(lhs.value) < TfEnum::GetFullName(rhs.value)
198 Возвращает lhs.GetValue() < rhs.GetValue()
```

<a id="sym-762532"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 201 · function

```
bool operator >(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 201–205

```
204 Возвращает rhs < lhs
```

<a id="sym-762533"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 207 · function

```
bool operator <=(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 207–211

```
210 Возвращает !(lhs > rhs)
```

<a id="sym-762534"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 213 · function

```
bool operator >=(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 213–217

```
216 Возвращает !(lhs < rhs)
```

<a id="sym-762535"></a>

## operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 226 · function

```
TfEnum operator |(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 226–235

```
228 Если (lhs.value.IsA(rhs.value.GetType()))
229   Возвращает TfEnum(lhs.value.GetType(), lhs.value.GetValueAsInt() | rhs.value.GetValueAsInt())
233 Вызывает TfPyThrowTypeError("Enum type mismatch")
234 Возвращает TfEnum()
```

<a id="sym-762536"></a>

## operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 236 · function

```
TfEnum operator |(Tf_PyEnumWrapper const & lhs,long rhs)
```

AST · строки 236–238

```
237 Возвращает TfEnum(lhs.value.GetType(), lhs.value.GetValueAsInt() | rhs)
```

<a id="sym-762537"></a>

## operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 239 · function

```
TfEnum operator |(long lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 239–241

```
240 Возвращает TfEnum(rhs.value.GetType(), lhs | rhs.value.GetValueAsInt())
```

<a id="sym-762538"></a>

## operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 243 · function

```
TfEnum operator &(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 243–252

```
245 Если (lhs.value.IsA(rhs.value.GetType()))
246   Возвращает TfEnum(lhs.value.GetType(), lhs.value.GetValueAsInt() & rhs.value.GetValueAsInt())
250 Вызывает TfPyThrowTypeError("Enum type mismatch")
251 Возвращает TfEnum()
```

<a id="sym-762539"></a>

## operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 253 · function

```
TfEnum operator &(Tf_PyEnumWrapper const & lhs,long rhs)
```

AST · строки 253–255

```
254 Возвращает TfEnum(lhs.value.GetType(), lhs.value.GetValueAsInt() & rhs)
```

<a id="sym-762540"></a>

## operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 256 · function

```
TfEnum operator &(long lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 256–258

```
257 Возвращает TfEnum(rhs.value.GetType(), lhs & rhs.value.GetValueAsInt())
```

<a id="sym-762541"></a>

## operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 260 · function

```
TfEnum operator ^(Tf_PyEnumWrapper const & lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 260–269

```
262 Если (lhs.value.IsA(rhs.value.GetType()))
263   Возвращает TfEnum(lhs.value.GetType(), lhs.value.GetValueAsInt() ^ rhs.value.GetValueAsInt())
267 Вызывает TfPyThrowTypeError("Enum type mismatch")
268 Возвращает TfEnum()
```

<a id="sym-762542"></a>

## operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 270 · function

```
TfEnum operator ^(Tf_PyEnumWrapper const & lhs,long rhs)
```

AST · строки 270–272

```
271 Возвращает TfEnum(lhs.value.GetType(), lhs.value.GetValueAsInt() ^ rhs)
```

<a id="sym-762543"></a>

## operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 273 · function

```
TfEnum operator ^(long lhs,Tf_PyEnumWrapper const & rhs)
```

AST · строки 273–275

```
274 Возвращает TfEnum(rhs.value.GetType(), lhs ^ rhs.value.GetValueAsInt())
```

<a id="sym-762544"></a>

## operator ~

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 277 · function

```
TfEnum operator ~(Tf_PyEnumWrapper const & rhs)
```

AST · строки 277–279

```
278 Возвращает TfEnum(rhs.value.GetType(), ~rhs.value.GetValueAsInt())
```

<a id="sym-762545"></a>

## Tf_TypedPyEnumWrapper::Tf_TypedPyEnumWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 289 · function

```
Tf_TypedPyEnumWrapper::Tf_TypedPyEnumWrapper(std::string const & n,TfEnum const & val)
```

AST · строки 289–290

```
289 Инициализирует — : Tf_PyEnumWrapper(n, val)
290 Пустое тело функции.
```

<a id="sym-762546"></a>

## Tf_TypedPyEnumWrapper::GetValueFromName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 292 · function

```
pxr_boost::python::object Tf_TypedPyEnumWrapper::GetValueFromName(const std::string & name)
```

AST · строки 292–298

```
293 Объявляет — bool found = false;
294 Объявляет — const TfEnum value = TfEnum::GetValueFromName<T>(name, &found);
295 Возвращает found ? pxr_boost::python::object(value) : pxr_boost::python::object()
```

<a id="sym-762547"></a>

## Tf_PyCleanEnumName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 308 · prototype

```
TF_API std::string Tf_PyCleanEnumName(std::string name,bool stripPackageName=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-762548"></a>

## Tf_PyEnumAddAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 314 · prototype

```
TF_API void Tf_PyEnumAddAttribute(pxr_boost::python::scope & s,const std::string & name,const pxr_boost::python::object & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-762549"></a>

## TfPyWrapEnum::TfPyWrapEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 376 · function

```
TfPyWrapEnum::TfPyWrapEnum(std::string const & name=std::string ())
```

AST · строки 376–442

```
378 Объявляет — using namespace pxr_boost::python;
380 Объявляет — const bool explicitName = !name.empty();
383 Объявляет — std::string enumName = explicitName ? name : TfStringReplace(ArchGetDemangled(typeid(T)), "::", ".");
388 Объявляет — std::string baseName = TfStringGetBeforeSuffix(enumName);
389 Если (baseName == enumName)
390   Записывает в baseName значение std::string()
393 Если (!TfStringGetSuffix(enumName).empty())
394   Записывает в enumName значение TfStringGetSuffix(enumName)
398 Если (!explicitName)
399   Если (!baseName.empty())
400     Записывает в baseName значение Tf_PyCleanEnumName( baseName, /* stripPackageName = */ true)
403   Иначе
404     Записывает в enumName значение Tf_PyCleanEnumName( enumName, /* stripPackageName = */ true)
409 Если (IsScopedEnum)
412   Если (!baseName.empty())
413     Обновляет baseName операцией += с "."
415   Обновляет baseName операцией += с enumName
419 Объявляет — _EnumPyClassType enumClass(enumName.c_str(), no_init);
420 Вызывает enumClass.def("GetValueFromName", &Tf_TypedPyEnumWrapper<T>::GetValueFromName, arg("name"))
421 Вызывает enumClass.staticmethod("GetValueFromName")
422 Вызывает enumClass.setattr("_baseName", baseName)
425 Вызывает Tf_PyEnumRegistry::GetInstance().RegisterEnumConversions<T>()
433 Объявляет — const bool stripPackageName = baseName.empty();
434 Вызывает _ExportValues(stripPackageName, enumClass)
439 Объявляет — const TfType &type = TfType::Find<T>();
440 Если (!type.IsUnknown())
441   Вызывает type.DefinePythonClass(enumClass)
```

<a id="sym-762550"></a>

## TfPyWrapEnum::_ExportValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyEnum.h, строка 449 · function

```
void TfPyWrapEnum::_ExportValues(bool stripPackageName,_EnumPyClassType & enumClass)
```

AST · строки 449–486

```
450 Объявляет — pxr_boost::python::list valueList;
452 Перебор — for (const std::string& name : TfEnum::GetAllNames<T>())
453   Объявляет — bool success = false;
454   Объявляет — TfEnum enumValue = TfEnum::GetValueFromName<T>(name, &success);
455   Если (!success)
456     Переходит к следующей итерации — continue;
459   Объявляет — const std::string cleanedName = Tf_PyCleanEnumName(name, stripPackageName);
463   Объявляет — Tf_TypedPyEnumWrapper<T> wrappedValue(cleanedName, enumValue);
464   Объявляет — pxr_boost::python::object pyValue(wrappedValue);
467   Вызывает Tf_PyEnumRegistry::GetInstance().RegisterValue(enumValue, pyValue)
470   Объявляет — std::string valueName = wrappedValue.GetName();
471   Если (IsScopedEnum)
473     Объявляет — pxr_boost::python::scope s(enumClass);
474     Вызывает Tf_PyEnumAddAttribute(s, valueName, pyValue)
475   Иначе
477     Объявляет — pxr_boost::python::scope s;
478     Вызывает Tf_PyEnumAddAttribute(s, valueName, pyValue)
481   Вызывает valueList.append(pyValue)
485 Вызывает enumClass.setattr("allValues", pxr_boost::python::tuple(valueList))
```

<a id="sym-762551"></a>

## TfPyConvertTfErrorsToPythonException

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API bool TfPyConvertTfErrorsToPythonException(TfErrorMark const & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-762552"></a>

## TfPyConvertPythonExceptionToTfErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 32 · prototype

```
TF_API void TfPyConvertPythonExceptionToTfErrors()
```

Реализация для этой записи пока не установлена.

<a id="sym-762553"></a>

## TfPyRaiseOnError::ErrorMarkAndArgs::ErrorMarkAndArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 61 · function

```
TfPyRaiseOnError::ErrorMarkAndArgs::ErrorMarkAndArgs(BaseArgs base_)
```

AST · строки 61–61

```
61 Инициализирует — : base(base_)
61 Пустое тело функции.
```

<a id="sym-762554"></a>

## TfPyRaiseOnError::ErrorMarkAndArgs::operator const BaseArgs&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 62 · function

```
TfPyRaiseOnError::ErrorMarkAndArgs::operator const BaseArgs&() const
```

Границы Ctags · строки 62–62

```
62 Возвращает base
```

<a id="sym-762555"></a>

## TfPyRaiseOnError::ErrorMarkAndArgs::operator BaseArgs&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 63 · function

```
TfPyRaiseOnError::ErrorMarkAndArgs::operator BaseArgs&()
```

Границы Ctags · строки 63–63

```
63 Возвращает base
```

<a id="sym-762556"></a>

## TfPyRaiseOnError::TfPyRaiseOnError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 70 · function

```
TfPyRaiseOnError::TfPyRaiseOnError()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-762557"></a>

## TfPyRaiseOnError::precall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 74 · function

```
bool TfPyRaiseOnError::precall(argument_package const & a)
```

Возвращает результат Base::precall с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Base::precall(a)
```

<a id="sym-762558"></a>

## TfPyRaiseOnError::postcall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyError.h, строка 78 · function

```
PyObject * TfPyRaiseOnError::postcall(argument_package const & a,PyObject * result)
```

AST · строки 78–85

```
79 Записывает в result значение Base::postcall(a, result)
80 Если (result && TfPyConvertTfErrorsToPythonException(a.errorMark))
81   Вызывает Py_DECREF(result)
82   Записывает в result значение NULL
84 Возвращает result
```

<a id="sym-762559"></a>

## TfPyExceptionState::TfPyExceptionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 17 · function

```
TfPyExceptionState::TfPyExceptionState(pxr_boost::python::handle<> const & type,pxr_boost::python::handle<> const & value,pxr_boost::python::handle<> const & trace)
```

AST · строки 17–20

```
19 Инициализирует — : _type(type), _value(value), _trace(trace)
20 Пустое тело функции.
```

<a id="sym-762560"></a>

## TfPyExceptionState::~TfPyExceptionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 23 · prototype

```
TF_API TfPyExceptionState::~TfPyExceptionState()
```

Реализация для этой записи пока не установлена.

<a id="sym-762561"></a>

## TfPyExceptionState::TfPyExceptionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 26 · prototype

```
TF_API TfPyExceptionState::TfPyExceptionState(TfPyExceptionState const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-762562"></a>

## TfPyExceptionState::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 29 · prototype

```
TF_API TfPyExceptionState & TfPyExceptionState::operator =(TfPyExceptionState const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-762563"></a>

## TfPyExceptionState::Fetch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 35 · prototype

```
TF_API TfPyExceptionState TfPyExceptionState::Fetch()
```

[Одноимённые определения макроса](macros.md#macro-573)

<a id="sym-762564"></a>

## TfPyExceptionState::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 37 · function

```
pxr_boost::python::handle<> const & TfPyExceptionState::GetType() const
```

Границы Ctags · строки 37–37

```
37 Возвращает _type
```

<a id="sym-762565"></a>

## TfPyExceptionState::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 38 · function

```
pxr_boost::python::handle<> const & TfPyExceptionState::GetValue() const
```

Границы Ctags · строки 38–38

```
38 Возвращает _value
```

<a id="sym-762566"></a>

## TfPyExceptionState::GetTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 39 · function

```
pxr_boost::python::handle<> const & TfPyExceptionState::GetTrace() const
```

Границы Ctags · строки 39–39

```
39 Возвращает _trace
```

<a id="sym-762567"></a>

## TfPyExceptionState::Restore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 44 · prototype

```
TF_API void TfPyExceptionState::Restore()
```

Реализация для этой записи пока не установлена.

<a id="sym-762568"></a>

## TfPyExceptionState::GetExceptionString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyExceptionState.h, строка 49 · prototype

```
TF_API std::string TfPyExceptionState::GetExceptionString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-762569"></a>

## TfPyFunctionFromPython::Call::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 38 · function

```
Ret TfPyFunctionFromPython::Call::operator ()(Args...args)
```

AST · строки 38–41

```
39 Объявляет — TfPyLock lock;
40 Возвращает TfPyCall<Ret>(callable)(args...)
```

<a id="sym-762570"></a>

## TfPyFunctionFromPython::CallWeak::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 48 · function

```
Ret TfPyFunctionFromPython::CallWeak::operator ()(Args...args)
```

AST · строки 48–58

```
49 Объявляет — using namespace pxr_boost::python;
51 Объявляет — TfPyLock lock;
52 Объявляет — object callable(handle<>(borrowed(PyWeakref_GetObject(weak.ptr()))));
53 Если (TfPyIsNone(callable))
54   Вызывает TF_WARN("Tried to call an expired python callback")
55   Возвращает Ret()
57 Возвращает TfPyCall<Ret>(callable)(args...)
```

<a id="sym-762571"></a>

## TfPyFunctionFromPython::CallMethod::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 66 · function

```
Ret TfPyFunctionFromPython::CallMethod::operator ()(Args...args)
```

AST · строки 66–78

```
67 Объявляет — using namespace pxr_boost::python;
70 Объявляет — TfPyLock lock;
71 Объявляет — PyObject *self = PyWeakref_GetObject(weakSelf.ptr());
72 Если (self == Py_None)
73   Вызывает TF_WARN("Tried to call a method on an expired python instance")
74   Возвращает Ret()
76 Объявляет — object method(handle<>(PyMethod_New(func.ptr(), self)));
77 Возвращает TfPyCall<Ret>(method)(args...)
```

<a id="sym-762572"></a>

## TfPyFunctionFromPython::TfPyFunctionFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 81 · function

```
TfPyFunctionFromPython::TfPyFunctionFromPython()
```

AST · строки 81–83

```
82 Вызывает RegisterFunctionType<std::function<Ret (Args...)>>()
```

<a id="sym-762573"></a>

## TfPyFunctionFromPython::RegisterFunctionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 87 · function

```
void TfPyFunctionFromPython::RegisterFunctionType()
```

AST · строки 87–91

```
88 Объявляет — using namespace pxr_boost::python;
89 Вызывает converter::registry:: insert(&convertible, &construct<FuncType>, type_id<FuncType>())
```

<a id="sym-762574"></a>

## TfPyFunctionFromPython::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 93 · function

```
void * TfPyFunctionFromPython::convertible(PyObject * obj)
```

AST · строки 93–95

```
94 Возвращает ((obj == Py_None) || PyCallable_Check(obj)) ? obj : 0
```

<a id="sym-762575"></a>

## TfPyFunctionFromPython::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyFunction.h, строка 98 · function

```
void TfPyFunctionFromPython::construct(PyObject * src,pxr_boost::python::converter::rvalue_from_python_stage1_data * data)
```

AST · строки 98–169

```
100 Объявляет — using std::string;
101 Объявляет — using namespace pxr_boost::python;
103 Объявляет — void *storage = ((converter::rvalue_from_python_storage<FuncType> *) data)->storage.bytes;
106 Если (src == Py_None)
107   Операция — new (storage) FuncType()
108 Иначе
129   Объявляет — object callable(handle<>(borrowed(src)));
130   Объявляет — PyObject *pyCallable = callable.ptr();
131   Объявляет — PyObject *self = PyMethod_Check(pyCallable) ? PyMethod_GET_SELF(pyCallable) : NULL;
135   Если (self)
138     Объявляет — object func(handle<>(borrowed(PyMethod_GET_FUNCTION( pyCallable))));
140     Объявляет — object weakSelf(handle<>(PyWeakref_NewRef(self, NULL)));
141     Операция — new (storage) FuncType(CallMethod{ TfPyObjWrapper(func), TfPyObjWrapper(weakSelf) })
147   Иначе
147     Если (PyObject_HasAttrString(pyCallable, "__name__") && extract<string>(callable.attr("__name__"))() == "<lambda>")
151       Операция — new (storage) FuncType(Call{TfPyObjWrapper(callable)})
152     Иначе
154       Если (PyObject *weakCallable = PyWeakref_NewRef(pyCallable, NULL))
156         Операция — new (storage) FuncType( CallWeak{TfPyObjWrapper( object(handle<>(weakCallable)))})
160       Иначе
162         Вызывает PyErr_Clear()
163         Операция — new (storage) FuncType(Call{TfPyObjWrapper(callable)})
168 Записывает в data->convertible значение storage
```

<a id="sym-762576"></a>

## Tf_PyIdentityHelper::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 52 · prototype

```
TF_API void Tf_PyIdentityHelper::Set(void const * id,PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-762577"></a>

## Tf_PyIdentityHelper::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 57 · prototype

```
TF_API PyObject * Tf_PyIdentityHelper::Get(void const * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-762578"></a>

## Tf_PyIdentityHelper::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 60 · prototype

```
TF_API void Tf_PyIdentityHelper::Erase(void const * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-762579"></a>

## Tf_PyIdentityHelper::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 65 · prototype

```
TF_API void Tf_PyIdentityHelper::Acquire(void const * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-762580"></a>

## Tf_PyIdentityHelper::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 70 · prototype

```
TF_API void Tf_PyIdentityHelper::Release(void const * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-762581"></a>

## Tf_PyReleasePythonIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 75 · function

```
void Tf_PyReleasePythonIdentity(Ptr const & ptr,PyObject * obj)
```

AST · строки 75–79

```
77 Вызывает Tf_PySetPythonIdentity(ptr, obj)
78 Вызывает Tf_PyIdentityHelper::Release(ptr.GetUniqueIdentifier())
```

<a id="sym-762582"></a>

## Tf_PyOwnershipRefBaseUniqueChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 81 · prototype

```
void Tf_PyOwnershipRefBaseUniqueChanged(TfRefBase const * refBase,bool isNowUnique)
```

Реализация для этой записи пока не установлена.

<a id="sym-762583"></a>

## Tf_PyOwnershipPtrMap::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 89 · prototype

```
TF_API void Tf_PyOwnershipPtrMap::Insert(TfRefBase * refBase,void const * uniqueId)
```

Реализация для этой записи пока не установлена.

<a id="sym-762584"></a>

## Tf_PyOwnershipPtrMap::Lookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 91 · prototype

```
TF_API void const * Tf_PyOwnershipPtrMap::Lookup(TfRefBase const * refBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-762585"></a>

## Tf_PyOwnershipPtrMap::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 93 · prototype

```
TF_API void Tf_PyOwnershipPtrMap::Erase(TfRefBase * refBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-762586"></a>

## Tf_PyOwnershipHelper::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 110 · function

```
void Tf_PyOwnershipHelper::Add(U const &,const void *,PyObject *)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-762587"></a>

## Tf_PyOwnershipHelper::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 112 · function

```
void Tf_PyOwnershipHelper::Remove(U const &,PyObject *)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-762588"></a>

## Tf_PyOwnershipHelper::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 121 · function

```
void Tf_PyOwnershipHelper::Add(Ptr ptr,const void * uniqueId,PyObject * self)
```

AST · строки 121–147

```
123 Объявляет — TfPyLock pyLock;
128 Объявляет — pxr_boost::python::handle<> capsule( PyCapsule_New( new Ptr(ptr), "refptr", +[](PyObject* capsule) { void* heldPtr = PyCapsule_GetPointer(capsule, "refptr"); delete static_cast<Ptr*>(heldPtr); }));
136 Объявляет — int ret = PyObject_SetAttrString(self, "__owner", capsule.get());
137 Если (ret == -1)
139   Вызывает TF_WARN("Could not set __owner attribute on python object!")
140   Вызывает PyErr_Clear()
141   Завершает вызов без значения
144 Объявляет — TfRefBase *refBase = static_cast<TfRefBase *>(get_pointer(ptr));
146 Вызывает Tf_PyOwnershipPtrMap::Insert(refBase, uniqueId)
```

<a id="sym-762589"></a>

## Tf_PyOwnershipHelper::Add::__anon6067cbfa0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 131 · function

```
Tf_PyOwnershipHelper::Add::__anon6067cbfa0102(PyObject* capsule)
```

Лямбда AST · строки 131–134

```
131 Захват лямбды — []
132 Объявляет — void* heldPtr = PyCapsule_GetPointer(capsule, "refptr");
133 Операция — delete static_cast<Ptr*>(heldPtr)
```

<a id="sym-762590"></a>

## Tf_PyOwnershipHelper::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 149 · function

```
void Tf_PyOwnershipHelper::Remove(Ptr ptr,PyObject * obj)
```

AST · строки 149–177

```
150 Объявляет — TfPyLock pyLock;
152 Если (!ptr)
154   Вызывает TF_CODING_ERROR("Removing ownership from null/expired ptr!")
155   Завершает вызов без значения
159 Если (PyObject_HasAttrString(obj, "__owner"))
165   Вызывает TF_AXIOM(!ptr->IsUnique())
168   Вызывает Tf_PyOwnershipPtrMap::Erase(get_pointer(ptr))
170   Если (PyObject_DelAttrString(obj, "__owner") == -1)
172     Вызывает TF_WARN("Undeletable __owner attribute on python object!")
173     Вызывает PyErr_Clear()
```

<a id="sym-762591"></a>

## Tf_PySetPythonIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 196 · function

```
std::enable_if_t<Tf_PyIsRefPtr<Ptr>::value> Tf_PySetPythonIdentity(Ptr const &,PyObject *)
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-762592"></a>

## Tf_PySetPythonIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 202 · function

```
std::enable_if_t<!Tf_PyIsRefPtr<Ptr>::value> Tf_PySetPythonIdentity(Ptr const & ptr,PyObject * obj)
```

AST · строки 202–210

```
204 Если (ptr.GetUniqueIdentifier())
205   Вызывает Tf_PyIdentityHelper::Set(ptr.GetUniqueIdentifier(), obj)
208   Вызывает ptr.EnableExtraNotification()
```

<a id="sym-762593"></a>

## Tf_PyGetPythonIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 213 · function

```
PyObject * Tf_PyGetPythonIdentity(Ptr const & ptr)
```

AST · строки 213–217

```
215 Объявляет — PyObject *ret = Tf_PyIdentityHelper::Get(ptr.GetUniqueIdentifier());
216 Возвращает ret
```

<a id="sym-762594"></a>

## Tf_PyRemovePythonOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 220 · function

```
void Tf_PyRemovePythonOwnership(Ptr const & t,PyObject * obj)
```

AST · строки 220–223

```
222 Вызывает Tf_PyOwnershipHelper<Ptr>::Remove(t, obj)
```

<a id="sym-762595"></a>

## Tf_PyAddPythonOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyIdentity.h, строка 226 · function

```
void Tf_PyAddPythonOwnership(Ptr const & t,const void * uniqueId,PyObject * obj)
```

AST · строки 226–229

```
228 Вызывает Tf_PyOwnershipHelper<Ptr>::Add(t, uniqueId, obj)
```

<a id="sym-762596"></a>

## TfPyInitialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInterpreter.h, строка 29 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API void TfPyInitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-762597"></a>

## TfPyRunSimpleString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInterpreter.h, строка 40 · prototype

```
TF_API int TfPyRunSimpleString(const std::string & cmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-762598"></a>

## TfPyRunString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInterpreter.h, строка 58 · prototype

```
TF_API pxr_boost::python::handle<> TfPyRunString(const std::string & cmd,int start,pxr_boost::python::object const & globals=pxr_boost::python::object (),pxr_boost::python::object const & locals=pxr_boost::python::object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762599"></a>

## TfPyRunFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInterpreter.h, строка 79 · prototype

```
TF_API pxr_boost::python::handle<> TfPyRunFile(const std::string & filename,int start,pxr_boost::python::object const & globals=pxr_boost::python::object (),pxr_boost::python::object const & locals=pxr_boost::python::object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762600"></a>

## Tf_ArgToPy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 41 · function

```
PXR_NAMESPACE_OPEN_SCOPE pxr_boost::python::object Tf_ArgToPy(const T & value)
```

Возвращает результат pxr_boost::python::object с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает pxr_boost::python::object(value)
```

<a id="sym-762601"></a>

## Tf_ArgToPy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 47 · prototype

```
TF_API pxr_boost::python::object Tf_ArgToPy(const std::nullptr_t & value)
```

Комментарий исходника

```
Convert nullptr to None.
```

<a id="sym-762602"></a>

## TfPyKwArg::TfPyKwArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 72 · function

```
TfPyKwArg::TfPyKwArg(const std::string & nameIn,const T & valueIn)
```

AST · строки 72–80

```
73 Инициализирует — : name(nameIn)
76 Объявляет — TfPyLock lock;
79 Записывает в value значение Tf_ArgToPy(valueIn)
```

<a id="sym-762603"></a>

## Tf_BuildPyInvokeKwArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 92 · prototype

```
TF_API void Tf_BuildPyInvokeKwArgs(pxr_boost::python::dict * kwArgsOut)
```

Комментарий исходника

```
Variadic helper: trivial base case.
```

<a id="sym-762604"></a>

## Tf_BuildPyInvokeKwArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 98 · function

```
void Tf_BuildPyInvokeKwArgs(pxr_boost::python::dict * kwArgsOut,const Arg & kwArg,RestArgs...rest)
```

AST · строки 98–108

```
105 Операция — static_assert( std::is_same<Arg, TfPyKwArg>::value, "Non-keyword args not allowed after keyword args");
```

<a id="sym-762605"></a>

## Tf_BuildPyInvokeKwArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 112 · function

```
void Tf_BuildPyInvokeKwArgs(pxr_boost::python::dict * kwArgsOut,const TfPyKwArg & kwArg,RestArgs...rest)
```

AST · строки 112–122

```
118 Записывает в (*kwArgsOut)[kwArg.name] значение kwArg.value.Get()
121 Вызывает Tf_BuildPyInvokeKwArgs(kwArgsOut, rest...)
```

<a id="sym-762606"></a>

## Tf_BuildPyInvokeArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 125 · prototype

```
TF_API void Tf_BuildPyInvokeArgs(pxr_boost::python::list * posArgsOut,pxr_boost::python::dict * kwArgsOut)
```

Комментарий исходника

```
Variadic helper: trivial base case.
```

<a id="sym-762607"></a>

## Tf_BuildPyInvokeArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 131 · function

```
void Tf_BuildPyInvokeArgs(pxr_boost::python::list * posArgsOut,pxr_boost::python::dict * kwArgsOut,const Arg & arg,RestArgs...rest)
```

AST · строки 131–143

```
139 Вызывает posArgsOut->append(Tf_ArgToPy(arg))
142 Вызывает Tf_BuildPyInvokeArgs(posArgsOut, kwArgsOut, rest...)
```

<a id="sym-762608"></a>

## Tf_BuildPyInvokeArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 147 · function

```
void Tf_BuildPyInvokeArgs(pxr_boost::python::list * posArgsOut,pxr_boost::python::dict * kwArgsOut,const TfPyKwArg & kwArg,RestArgs...rest)
```

Передаёт управление Tf_BuildPyInvokeKwArgs с аргументами kwArgsOut, kwArg, rest.... Сам вызов записан как отдельная инструкция.

AST · строки 147–157

```
156 Вызывает Tf_BuildPyInvokeKwArgs(kwArgsOut, kwArg, rest...)
```

<a id="sym-762609"></a>

## Tf_PyInvokeImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 167 · prototype

```
TF_API bool Tf_PyInvokeImpl(const std::string & moduleName,const std::string & callableExpr,const pxr_boost::python::list & posArgs,const pxr_boost::python::dict & kwArgs,pxr_boost::python::object * resultObjOut)
```

Комментарий исходника

```
Helper for TfPyInvokeAndExtract.
```

<a id="sym-762610"></a>

## TfPyInvokeAndReturn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 176 · prototype

```
bool TfPyInvokeAndReturn(const std::string & moduleName,const std::string & callableExpr,pxr_boost::python::object * resultOut,Args...args)
```

[Разбор связанной реализации](symbols-0763.md#sym-762612)

Комментарий исходника

```
Forward declaration.
```

<a id="sym-762611"></a>

## TfPyInvokeAndExtract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 234 · function

```
bool TfPyInvokeAndExtract(const std::string & moduleName,const std::string & callableExpr,Result * resultOut,Args...args)
```

AST · строки 234–264

```
240 Если (!resultOut)
241   Вызывает TF_CODING_ERROR("Bad pointer to TfPyInvokeAndExtract")
242   Возвращает false
246 Вызывает TfPyInitialize()
247 Объявляет — TfPyLock lock;
249 Объявляет — pxr_boost::python::object resultObj;
250 Если (!TfPyInvokeAndReturn( moduleName, callableExpr, &resultObj, args...))
252   Возвращает false
256 Объявляет — pxr_boost::python::extract<Result> extractor(resultObj);
257 Если (!extractor.check())
258   Вызывает TF_CODING_ERROR("Result type mismatched or not convertible")
259   Возвращает false
261 Записывает в *resultOut значение extractor()
263 Возвращает true
```

<a id="sym-762612"></a>

## TfPyInvokeAndReturn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 271 · function

```
bool TfPyInvokeAndReturn(const std::string & moduleName,const std::string & callableExpr,pxr_boost::python::object * resultOut,Args...args)
```

AST · строки 271–306

```
277 Если (!resultOut)
278   Вызывает TF_CODING_ERROR("Bad pointer to TfPyInvokeAndExtract")
279   Возвращает false
283 Вызывает TfPyInitialize()
284 Объявляет — TfPyLock lock;
286 Защищённый блок — try
288   Объявляет — pxr_boost::python::list posArgs;
289   Объявляет — pxr_boost::python::dict kwArgs;
290   Вызывает Tf_BuildPyInvokeArgs(&posArgs, &kwArgs, args...)
293   Если (!Tf_PyInvokeImpl( moduleName, callableExpr, posArgs, kwArgs, resultOut))
295     Возвращает false
298   Обработчик исключения — catch (pxr_boost::python::error_already_set const &)
300     Вызывает TfPyConvertPythonExceptionToTfErrors()
301     Вызывает PyErr_Clear()
302     Возвращает false
305 Возвращает true
```

<a id="sym-762613"></a>

## TfPyInvoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyInvoke.h, строка 312 · function

```
bool TfPyInvoke(const std::string & moduleName,const std::string & callableExpr,Args...args)
```

AST · строки 312–324

```
318 Вызывает TfPyInitialize()
319 Объявляет — TfPyLock lock;
321 Объявляет — pxr_boost::python::object ignoredResult;
322 Возвращает TfPyInvokeAndReturn( moduleName, callableExpr, &ignoredResult, args...)
```

<a id="sym-762614"></a>

## TfPyLock::TfPyLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 108 · prototype

```
TF_API TfPyLock::TfPyLock()
```

Комментарий исходника

```
Acquires the Python GIL and swaps in callers thread state.
```

<a id="sym-762615"></a>

## TfPyLock::~TfPyLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 111 · prototype

```
TF_API TfPyLock::~TfPyLock()
```

Комментарий исходника

```
Releases Python GIL and restores prior threads state.
```

<a id="sym-762616"></a>

## TfPyLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 114 · prototype

```
TF_API void TfPyLock::Acquire()
```

Комментарий исходника

```
(Re)acquires GIL and thread state, if previously released.
```

<a id="sym-762617"></a>

## TfPyLock::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 117 · prototype

```
TF_API void TfPyLock::Release()
```

Комментарий исходника

```
Explicitly releases GIL and thread state.
```

<a id="sym-762618"></a>

## TfPyLock::BeginAllowThreads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 122 · prototype

```
TF_API void TfPyLock::BeginAllowThreads()
```

Комментарий исходника

```
Unlock the GIL temporarily to allow other threads to use python.
Typically this is used to unblock threads during operations like
blocking I/O.  The lock must be acquired when called.
```

<a id="sym-762619"></a>

## TfPyLock::EndAllowThreads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 126 · prototype

```
TF_API void TfPyLock::EndAllowThreads()
```

Комментарий исходника

```
End allowing other threads, reacquiring the lock state.
\a BeginAllowThreads must have been successfully called first.
```

<a id="sym-762620"></a>

## TfPyLock::TfPyLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 132 · prototype

```
TfPyLock::TfPyLock(_UnlockedTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-762621"></a>

## TfPyEnsureGILUnlockedObj::TfPyEnsureGILUnlockedObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyLock.h, строка 145 · prototype

```
TF_API TfPyEnsureGILUnlockedObj::TfPyEnsureGILUnlockedObj()
```

Комментарий исходника

```
Do nothing if the current thread does not have the GIL, otherwise unlock
the GIL, and relock upon destruction.
```

<a id="sym-762622"></a>

## WrapModule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModule.h, строка 32 · prototype

```
void WrapModule()
```

Комментарий исходника

```
Forward declare the function that will be provided that does the wrapping.
```

<a id="sym-762623"></a>

## Tf_PyInitWrapModule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModule.h, строка 37 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API void Tf_PyInitWrapModule(void (* wrapModule)(),const char * packageModule,const char * packageName,const char * packageTag,const char * packageTag2)
```

Реализация для этой записи пока не установлена.

<a id="sym-762624"></a>

## TF_PP_CAT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModule.h, строка 44 · function

```
ARCH_EXPORT void TF_PP_CAT(init_module_,MFB_PACKAGE_NAME)
```

AST с фрагментами · строки 44–53

```
46 Вызывает Tf_PyInitWrapModule( WrapModule, TF_PP_STRINGIZE(MFB_PACKAGE_MODULE), TF_PP_STRINGIZE(MFB_ALT_PACKAGE_NAME), "Wrap " TF_PP_STRINGIZE(MFB_ALT_PACKAGE_NAME), TF_PP_STRINGIZE(MFB_PACKAGE_NAME) )
```

<a id="sym-762625"></a>

## TF_PP_CAT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModule.h, строка 68 · function

```
PXR_NAMESPACE_CLOSE_SCOPE ARCH_EXPORT PyObject * TF_PP_CAT(PyInit__,MFB_PACKAGE_NAME)
```

AST с фрагментами · строки 68–85

```
70 Объявляет — static struct PyModuleDef moduledef = { PyModuleDef_HEAD_INIT, TF_PP_STRINGIZE(TF_PP_CAT(_, MFB_PACKAGE_NAME)), // m_name 0, // m_doc -1, // m_size NULL, // m_methods 0, // m_reload 0, // m_traverse 0, // m_clear 0, // m_free };
82 Объявляет — PXR_NAMESPACE_USING_DIRECTIVE return pxr_boost::python::detail::init_module(moduledef, TF_PP_CAT(init_module_, MFB_PACKAGE_NAME));
```

<a id="sym-762626"></a>

## TF_PP_CAT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModule.h, строка 101 · function

```
ARCH_EXPORT PyObject * TF_PP_CAT(PyInit_lib,MFB_PACKAGE_NAME)
```

AST с фрагментами · строки 101–118

```
103 Объявляет — static struct PyModuleDef moduledef = { PyModuleDef_HEAD_INIT, TF_PP_STRINGIZE(TF_PP_CAT(lib, MFB_PACKAGE_NAME)), // m_name 0, // m_doc -1, // m_size NULL, // m_methods 0, // m_reload 0, // m_traverse 0, // m_clear 0, // m_free };
115 Объявляет — PXR_NAMESPACE_USING_DIRECTIVE return pxr_boost::python::detail::init_module(moduledef, TF_PP_CAT(init_module_, MFB_PACKAGE_NAME));
```

<a id="sym-762627"></a>

## TfPyModuleWasLoaded::TfPyModuleWasLoaded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModuleNotice.h, строка 28 · function

```
TfPyModuleWasLoaded::TfPyModuleWasLoaded(std::string const & name)
```

AST · строки 28–28

```
28 Инициализирует — : _name(name)
28 Пустое тело функции.
```

<a id="sym-762628"></a>

## TfPyModuleWasLoaded::~TfPyModuleWasLoaded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModuleNotice.h, строка 31 · prototype

```
TF_API TfPyModuleWasLoaded::~TfPyModuleWasLoaded()
```

Реализация для этой записи пока не установлена.

<a id="sym-762629"></a>

## TfPyModuleWasLoaded::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyModuleNotice.h, строка 34 · function

```
std::string const & TfPyModuleWasLoaded::GetName()
```

Границы Ctags · строки 34–34

```
34 Возвращает _name
```

<a id="sym-762630"></a>

## Tf_PyNoticeObjectGenerator::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 36 · function

```
void Tf_PyNoticeObjectGenerator::Register()
```

AST · строки 36–39

```
38 Записывает в (*_generators)[typeid(T).name()] значение This::_Generate<T>
```

<a id="sym-762631"></a>

## Tf_PyNoticeObjectGenerator::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 42 · prototype

```
TF_API pxr_boost::python::object Tf_PyNoticeObjectGenerator::Invoke(TfNotice const & n)
```

Комментарий исходника

```
Produce a pxr_boost::python::object for the correct derived type of \a n.
```

<a id="sym-762632"></a>

## Tf_PyNoticeObjectGenerator::_Generate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 47 · function

```
pxr_boost::python::object Tf_PyNoticeObjectGenerator::_Generate(TfNotice const & n)
```

AST · строки 47–50

```
49 Возвращает pxr_boost::python::object(static_cast<T const &>(n))
```

<a id="sym-762633"></a>

## Tf_PyNoticeObjectGenerator::_Lookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 52 · prototype

```
MakeObjectFunc Tf_PyNoticeObjectGenerator::_Lookup(TfNotice const & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-762634"></a>

## TfPyNoticeWrapperBase::~TfPyNoticeWrapperBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 59 · prototype

```
TF_API TfPyNoticeWrapperBase::~TfPyNoticeWrapperBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-762635"></a>

## TfPyNoticeWrapperBase::GetNoticePythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 60 · prototype

```
pxr_boost::python::handle<> TfPyNoticeWrapperBase::GetNoticePythonObject() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-762636"></a>

## Tf_PyNoticeObjectFinder::~Tf_PyNoticeObjectFinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 65 · function

```
Tf_PyNoticeObjectFinder::~Tf_PyNoticeObjectFinder()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-762637"></a>

## Tf_PyNoticeObjectFinder::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 66 · function

```
pxr_boost::python::object Tf_PyNoticeObjectFinder::Find(void const * objPtr) const
```

AST · строки 66–71

```
67 Объявляет — using namespace pxr_boost::python;
68 Объявляет — TfPyLock lock;
69 Объявляет — Notice const *wrapper = static_cast<Notice const *>(objPtr);
70 Возвращает wrapper ? object(wrapper->GetNoticePythonObject()) : object()
```

<a id="sym-762638"></a>

## TfPyNoticeWrapper::Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 103 · function

```
ClassType TfPyNoticeWrapper::Wrap(std::string const & name=std::string ())
```

AST · строки 103–117

```
104 Объявляет — std::string wrappedName = name;
105 Если (wrappedName.empty())
107   Записывает в wrappedName значение TfType::Find<NoticeType>().GetTypeName()
108   Если (!TfStringGetSuffix(wrappedName, ':').empty())
109     Записывает в wrappedName значение TfStringGetSuffix(wrappedName, ':')
111 Вызывает Tf_PyNoticeObjectGenerator::Register<NoticeType>()
112 Вызывает Tf_RegisterPythonObjectFinderInternal (typeid(TfPyNoticeWrapper), new Tf_PyNoticeObjectFinder<TfPyNoticeWrapper>)
115 Возвращает ClassType(wrappedName.c_str(), pxr_boost::python::no_init) .def(TfTypePythonClass())
```

<a id="sym-762639"></a>

## TfPyNoticeWrapper::GetNoticePythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 120 · function

```
pxr_boost::python::handle<> TfPyNoticeWrapper::GetNoticePythonObject() const
```

AST · строки 120–123

```
121 Объявляет — TfPyLock lock;
122 Возвращает pxr_boost::python::handle<>(pxr_boost::python::borrowed(_self))
```

<a id="sym-762640"></a>

## TfPyNoticeWrapper::TfPyNoticeWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyNoticeWrapper.h, строка 128 · function

```
TfPyNoticeWrapper::TfPyNoticeWrapper(PyObject * self,Args...args)
```

AST · строки 128–130

```
129 Инициализирует — : NoticeType(args...) , _self(self)
130 Пустое тело функции.
```

<a id="sym-762641"></a>

## TfPyObjWrapper::TfPyObjWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 86 · prototype

```
TF_API TfPyObjWrapper::TfPyObjWrapper()
```

Комментарий исходника

```
Default construct a TfPyObjWrapper holding a reference to python None.
The GIL need not be held by the caller.
```

<a id="sym-762642"></a>

## TfPyObjWrapper::TfPyObjWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 91 · prototype

```
TF_API TfPyObjWrapper::TfPyObjWrapper(object obj)
```

Комментарий исходника

```
Construct a TfPyObjectWrapper wrapping \a obj.
The GIL must be held by the caller.  Note, allowing the implicit
conversion is intended here.
```

<a id="sym-762643"></a>

## TfPyObjWrapper::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 98 · function

```
object const & TfPyObjWrapper::Get() const
```

Границы Ctags · строки 98–100

```
99 Возвращает *_objectPtr
```

<a id="sym-762644"></a>

## TfPyObjWrapper::ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 109 · prototype

```
TF_API PyObject * TfPyObjWrapper::ptr() const
```

Комментарий исходника

```
Underlying PyObject* access.
This method returns a pointer, so technically, the GIL need not be
held to call this. However, the caller is strongly advised to ensure
the GIL is held, since assigning this object to another or otherwise
operating on the returned object requires it.  The returned PyObject *
is a "borrowed reference", meaning that the underlying object's
reference count has not been incremented on behalf of the caller.
```

<a id="sym-762645"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 115 · function

```
size_t hash_value(TfPyObjWrapper const & o)
```

AST · строки 115–117

```
116 Возвращает (size_t) o.ptr()
```

<a id="sym-762646"></a>

## TfPyObjWrapper::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 121 · prototype

```
TF_API bool TfPyObjWrapper::operator ==(TfPyObjWrapper const & other) const
```

Комментарий исходника

```
Equality.
Returns true if \a other refers to the same python object.
```

<a id="sym-762647"></a>

## TfPyObjWrapper::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 125 · prototype

```
TF_API bool TfPyObjWrapper::operator !=(TfPyObjWrapper const & other) const
```

Комментарий исходника

```
Inequality.
Returns false if \a other refers to the same python object.
```

<a id="sym-762648"></a>

## TfPyObjWrapper::operator object const&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjWrapper.h, строка 132 · function

```
TfPyObjWrapper::operator object const&() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–134

```
133 Возвращает Get()
```

<a id="sym-762649"></a>

## Tf_PyObjectFinderBase::~Tf_PyObjectFinderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 23 · prototype

```
TF_API Tf_PyObjectFinderBase::~Tf_PyObjectFinderBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-762650"></a>

## Tf_PyObjectFinderBase::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 24 · prototype

```
pxr_boost::python::object Tf_PyObjectFinderBase::Find(void const * objPtr) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-762651"></a>

## Tf_PyObjectFinder::~Tf_PyObjectFinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 29 · function

```
Tf_PyObjectFinder::~Tf_PyObjectFinder()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-762652"></a>

## Tf_PyObjectFinder::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 30 · function

```
pxr_boost::python::object Tf_PyObjectFinder::Find(void const * objPtr) const
```

AST · строки 30–36

```
31 Объявляет — using namespace pxr_boost::python;
32 Объявляет — TfPyLock lock;
33 Объявляет — void *p = const_cast<void *>(objPtr);
34 Объявляет — PyObject *obj = Tf_PyGetPythonIdentity(PtrType(static_cast<T *>(p)));
35 Возвращает obj ? object(handle<>(obj)) : object()
```

<a id="sym-762653"></a>

## Tf_RegisterPythonObjectFinderInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 40 · prototype

```
TF_API void Tf_RegisterPythonObjectFinderInternal(std::type_info const & type,Tf_PyObjectFinderBase const * finder)
```

Реализация для этой записи пока не установлена.

<a id="sym-762654"></a>

## Tf_RegisterPythonObjectFinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 44 · function

```
void Tf_RegisterPythonObjectFinder()
```

AST · строки 44–47

```
45 Вызывает Tf_RegisterPythonObjectFinderInternal(typeid(T), new Tf_PyObjectFinder<T, PtrType>())
```

<a id="sym-762655"></a>

## Tf_FindPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyObjectFinder.h, строка 50 · prototype

```
TF_API pxr_boost::python::object Tf_FindPythonObject(void const * objPtr,std::type_info const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-762656"></a>

## TfPyOptional::object_from_python::object_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 32 · function

```
TfPyOptional::object_from_python::object_from_python()
```

AST · строки 32–36

```
33 Вызывает pxr_boost::python::converter::registry::push_back (&TfromPy::convertible, &TfromPy::construct, pxr_boost::python::type_id<T>())
```

<a id="sym-762657"></a>

## TfPyOptional::register_python_conversion::register_python_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 42 · function

```
TfPyOptional::register_python_conversion::register_python_conversion()
```

AST · строки 42–45

```
43 Вызывает pxr_boost::python::to_python_converter<T, TtoPy>()
44 Вызывает object_from_python<T, TfromPy>()
```

<a id="sym-762658"></a>

## TfPyOptional::python_optional::python_optional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 51 · prototype

```
TfPyOptional::python_optional::python_optional(const python_optional &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762659"></a>

## TfPyOptional::python_optional::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 52 · prototype

```
python_optional & TfPyOptional::python_optional::operator =(const python_optional &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762660"></a>

## TfPyOptional::python_optional::optional_to_python::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 56 · function

```
PyObject * TfPyOptional::python_optional::optional_to_python::convert(const Optional & value)
```

AST · строки 56–64

```
58 Если (value)
59   Объявляет — pxr_boost::python::object obj = TfPyObject(*value);
60   Вызывает Py_INCREF(obj.ptr())
61   Возвращает obj.ptr()
63 Возвращает pxr_boost::python::detail::none()
```

<a id="sym-762661"></a>

## TfPyOptional::python_optional::optional_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 70 · function

```
void * TfPyOptional::python_optional::optional_from_python::convertible(PyObject * source)
```

AST · строки 70–78

```
72 Объявляет — using namespace pxr_boost::python::converter;
74 Если ((source == Py_None) || pxr_boost::python::extract<T>(source).check())
75   Возвращает source
77 Возвращает NULL
```

<a id="sym-762662"></a>

## TfPyOptional::python_optional::optional_from_python::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 80 · function

```
void TfPyOptional::python_optional::optional_from_python::construct(PyObject * source,pxr_boost::python::converter::rvalue_from_python_stage1_data * data)
```

AST · строки 80–95

```
83 Объявляет — using namespace pxr_boost::python::converter;
85 Объявляет — void * const storage = ((rvalue_from_python_storage<T> *)data)->storage.bytes;
88 Если (data->convertible == Py_None)
89   Операция — new (storage) Optional()
90 Иначе
91   Операция — new (storage) Optional(pxr_boost::python::extract<T>(source))
94 Записывает в data->convertible значение storage
```

<a id="sym-762663"></a>

## TfPyOptional::python_optional::python_optional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOptional.h, строка 98 · function

```
TfPyOptional::python_optional::python_optional()
```

AST · строки 98–103

```
99 Вызывает register_python_conversion< std::optional<T>, optional_to_python<std::optional<T>>, optional_from_python<std::optional<T>>>()
```

<a id="sym-762664"></a>

## TfPyMethodResult::TfPyMethodResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 34 · function

```
TfPyMethodResult::TfPyMethodResult(PyObject * x)
```

AST · строки 34–36

```
35 Инициализирует — : m_obj(x)
36 Пустое тело функции.
```

<a id="sym-762665"></a>

## TfPyMethodResult::TfPyMethodResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 40 · prototype

```
TfPyMethodResult::TfPyMethodResult(TfPyMethodResult const & other)
```

Комментарий исходника

```
Implement copy to do python refcounting while holding the GIL.
```

<a id="sym-762666"></a>

## TfPyMethodResult::~TfPyMethodResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 43 · prototype

```
TfPyMethodResult::~TfPyMethodResult()
```

Комментарий исходника

```
Implement dtor to do python refcounting while holding the GIL.
```

<a id="sym-762667"></a>

## TfPyMethodResult::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 46 · prototype

```
TfPyMethodResult & TfPyMethodResult::operator =(TfPyMethodResult const & other)
```

Комментарий исходника

```
Implement assign to do python refcounting while holding the GIL.
```

<a id="sym-762668"></a>

## TfPyMethodResult::operator T

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 49 · function

```
TfPyMethodResult::operator T()
```

Границы Ctags · строки 49–54

```
51 Объявляет — TfPyLock lock;
52 Объявляет — pxr_boost::python::converter::return_from_python<T> converter;
53 Возвращает converter(m_obj.release())
```

<a id="sym-762669"></a>

## TfPyMethodResult::operator T&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 57 · function

```
TfPyMethodResult::operator T&() const
```

Границы Ctags · строки 57–63

```
59 Объявляет — TfPyLock lock;
60 Объявляет — pxr_boost::python::converter::return_from_python<T&> converter;
61 Возвращает converter( const_cast<pxr_boost::python::handle<>&>(m_obj).release())
```

<a id="sym-762670"></a>

## TfPyMethodResult::as

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 66 · function

```
T TfPyMethodResult::as(pxr_boost::python::type<T> * =0)
```

Границы Ctags · строки 66–71

```
68 Объявляет — TfPyLock lock;
69 Объявляет — pxr_boost::python::converter::return_from_python<T> converter;
70 Возвращает converter(m_obj.release())
```

<a id="sym-762671"></a>

## TfPyMethodResult::unchecked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 74 · function

```
T TfPyMethodResult::unchecked(pxr_boost::python::type<T> * =0)
```

Границы Ctags · строки 74–78

```
76 Объявляет — TfPyLock lock;
77 Возвращает pxr_boost::python::extract<T>(m_obj)()
```

<a id="sym-762672"></a>

## TfPyOverride::_PyObjArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 102 · function

```
char TfPyOverride::_PyObjArg()
```

AST · строки 102–105

```
104 Возвращает 'O'
```

<a id="sym-762673"></a>

## TfPyOverride::TfPyOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 109 · function

```
TfPyOverride::TfPyOverride(pxr_boost::python::handle<> callable)
```

AST · строки 109–111

```
110 Инициализирует — : TfPyObjWrapper(pxr_boost::python::object(callable))
111 Пустое тело функции.
```

<a id="sym-762674"></a>

## TfPyOverride::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyOverride.h, строка 117 · function

```
TfPyMethodResult TfPyOverride::operator ()(Args const &...args) const
```

AST · строки 117–131

```
119 Объявляет — TfPyLock lock;
122 Объявляет — static const char pyCallFormat[] = { '(', _PyObjArg<Args>()..., ')', '\0' };
125 Объявляет — TfPyMethodResult x( PyEval_CallFunction( this->ptr(), const_cast<char*>(pyCallFormat), pxr_boost::python::converter::arg_to_python<Args>(args).get()...));
130 Возвращает x
```

<a id="sym-762675"></a>

## TfPyPolymorphic::GetOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 42 · function

```
Override TfPyPolymorphic::GetOverride(char const * func) const
```

AST · строки 42–105

```
43 Объявляет — TfPyLock pyLock;
45 Объявляет — using namespace pxr_boost::python;
51 Объявляет — PyObject * m_self = detail::wrapper_base_::get_owner(*this);
52 Если (m_self)
57   Если (handle<> m = handle<>( allow_null( PyObject_GetAttrString( m_self, const_cast<char*>(func)))) )
65     Объявляет — type_handle typeHandle = objects::registered_class_object( typeid(Derived));
68     Объявляет — PyTypeObject* class_object = typeHandle.get();
70     Объявляет — PyObject* func_object = 0;
72     Если ( PyMethod_Check(m.get()) && ((PyMethodObject*)m.get())->im_self == m_self && class_object->tp_dict != 0 )
79       Объявляет — handle<> borrowed_f( allow_null( PyObject_GetAttrString( (PyObject *)class_object, const_cast<char*>(func))));
86       Вызывает PyErr_Clear()
89       Если (borrowed_f && PyCallable_Check(borrowed_f.get()))
90         Записывает в func_object значение borrowed_f.get()
98     Если (func_object != ((PyMethodObject*)m.get())->im_func)
99       Возвращает Override(m)
102 Вызывает PyErr_Clear()
104 Возвращает Override(handle<>(detail::none()))
```

<a id="sym-762676"></a>

## TfPyPolymorphic::GetPureOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 107 · function

```
Override TfPyPolymorphic::GetPureOverride(char const * func) const
```

AST · строки 107–122

```
108 Объявляет — TfPyLock pyLock;
109 Объявляет — Override ret = GetOverride(func);
110 Если (!ret)
115   Вызывает PyErr_SetString(PyExc_AttributeError, TfStringPrintf ("Pure virtual method '%s' called -- " "must provide a python implementation.", func).c_str())
119   Вызывает TfPyConvertPythonExceptionToTfErrors()
121 Возвращает ret
```

<a id="sym-762677"></a>

## TfPyPolymorphic::CallPureVirtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 125 · function

```
TfPyCall<Ret> TfPyPolymorphic::CallPureVirtual(char const * func) const
```

AST · строки 125–128

```
126 Объявляет — TfPyLock lock;
127 Возвращает TfPyCall<Ret>(GetPureOverride(func))
```

<a id="sym-762678"></a>

## TfPyPolymorphic::CallVirtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 132 · prototype

```
std::function<Ret (Arg...)> TfPyPolymorphic::CallVirtual(char const * fname,Ret (Cls::* defaultImpl)(Arg...))
```

Реализация для этой записи пока не установлена.

<a id="sym-762679"></a>

## TfPyPolymorphic::CallVirtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 138 · prototype

```
std::function<Ret (Arg...)> TfPyPolymorphic::CallVirtual(char const * fname,Ret (Cls::* defaultImpl)(Arg...)const) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762680"></a>

## TfPyPolymorphic::~TfPyPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 143 · prototype

```
TfPyPolymorphic::~TfPyPolymorphic()
```

[Разбор связанной реализации](symbols-0763.md#sym-762683)

<a id="sym-762681"></a>

## TfPyPolymorphic::_BindMemFn::_BindMemFn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 156 · function

```
TfPyPolymorphic::_BindMemFn::_BindMemFn(MemFn memFn,Cls * obj)
```

AST · строки 156–159

```
157 Инициализирует — : _memFn(memFn) , _obj(obj)
159 Пустое тело функции.
```

<a id="sym-762682"></a>

## TfPyPolymorphic::_BindMemFn::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 162 · function

```
Ret TfPyPolymorphic::_BindMemFn::operator ()(Args...args) const
```

AST с фрагментами · строки 162–165

```
164 Возвращает (_obj->*_memFn)(args...)
```

<a id="sym-762683"></a>

## TfPyPolymorphic::~TfPyPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 174 · function

```
TfPyPolymorphic::~TfPyPolymorphic()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-762684"></a>

## TfPyPolymorphic::CallVirtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 182 · function

```
std::function<Ret (Args...)> TfPyPolymorphic::CallVirtual(char const * fname,Ret (Cls::* defaultImpl)(Args...))
```

AST · строки 182–193

```
186 Операция — static_assert(std::is_base_of<This, Cls>::value, "This must be a base of Cls.");
188 Объявляет — TfPyLock lock;
189 Если (Override o = GetOverride(fname))
190   Возвращает std::function<Ret (Args...)>(TfPyCall<Ret>(o))
191 Возвращает _BindMemFn<Ret, Cls, Args...>( defaultImpl, static_cast<Cls *>(this))
```

<a id="sym-762685"></a>

## TfPyPolymorphic::CallVirtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 199 · function

```
std::function<Ret (Args...)> TfPyPolymorphic::CallVirtual(char const * fname,Ret (Cls::* defaultImpl)(Args...)const) const
```

AST · строки 199–210

```
203 Операция — static_assert(std::is_base_of<This, Cls>::value, "This must be a base of Cls.");
205 Объявляет — TfPyLock lock;
206 Если (Override o = GetOverride(fname))
207   Возвращает std::function<Ret (Args...)>(TfPyCall<Ret>(o))
208 Возвращает _BindMemFn<Ret, Cls const, Args...>( defaultImpl, static_cast<Cls const *>(this))
```

<a id="sym-762686"></a>

## TfPyProtectedVirtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPolymorphic.h, строка 244 · function

```
Tf_PyMemberFunctionPointerUpcast<Base,Fn>::Type TfPyProtectedVirtual(Fn fn)
```

AST · строки 244–249

```
246 Операция — typedef typename Tf_PyMemberFunctionPointerUpcast<Base, Fn>::Type Ret;
248 Возвращает static_cast<Ret>(fn)
```

<a id="sym-762687"></a>

## TfMakePyPtr::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 69 · function

```
Result TfMakePyPtr::Execute(Ptr const & p)
```

AST · строки 69–91

```
72 Если (!p.GetUniqueIdentifier())
73   Возвращает Result(pxr_boost::python::detail::none(), false)
79 Вызывает get_pointer(p)
81 Если (PyObject *id = Tf_PyGetPythonIdentity(p))
82   Возвращает Result(id, false)
86 Объявляет — PyObject *res = pxr_boost::python::objects::make_ptr_instance <Pointee, Holder>::execute(p);
90 Возвращает Result(res, res != Py_None)
```

<a id="sym-762688"></a>

## Tf_PyDefHelpers::_IsPtrExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 115 · function

```
bool Tf_PyDefHelpers::_IsPtrExpired(object const & self)
```

AST · строки 115–123

```
116 Защищённый блок — try
117   Объявляет — PtrType p = extract<PtrType>(self);
118   Возвращает !p
119   Обработчик исключения — catch (pxr_boost::python::error_already_set const &)
120     Вызывает PyErr_Clear()
121     Возвращает true
```

<a id="sym-762689"></a>

## Tf_PyDefHelpers::_IsPtrValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 126 · function

```
bool Tf_PyDefHelpers::_IsPtrValid(object const & self)
```

AST · строки 126–128

```
127 Возвращает !_IsPtrExpired<PtrType>(self)
```

<a id="sym-762690"></a>

## Tf_PyDefHelpers::_ArePtrsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 131 · function

```
bool Tf_PyDefHelpers::_ArePtrsEqual(PtrType const & self,PtrType const & other)
```

Результат определяет оператор == для левого операнда self и правого операнда other.

AST · строки 131–132

```
132 Возвращает self == other
```

<a id="sym-762691"></a>

## Tf_PyDefHelpers::_ArePtrsNotEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 134 · function

```
bool Tf_PyDefHelpers::_ArePtrsNotEqual(PtrType const & self,PtrType const & other)
```

Результат определяет оператор != для левого операнда self и правого операнда other.

AST · строки 134–135

```
135 Возвращает self != other
```

<a id="sym-762692"></a>

## Tf_PyDefHelpers::_ArePtrsLessThan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 137 · function

```
bool Tf_PyDefHelpers::_ArePtrsLessThan(PtrType const & self,PtrType const & other)
```

Результат определяет оператор < для левого операнда self и правого операнда other.

AST · строки 137–138

```
138 Возвращает self < other
```

<a id="sym-762693"></a>

## Tf_PyDefHelpers::_PtrFromPythonConversionPolicy::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 144 · function

```
void Tf_PyDefHelpers::_PtrFromPythonConversionPolicy::Apply(PtrType const &,PyObject *)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-762694"></a>

## Tf_PyDefHelpers::_PtrFromPythonConversionPolicy::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 151 · function

```
void Tf_PyDefHelpers::_PtrFromPythonConversionPolicy::Apply(TfRefPtr<T> const & p,PyObject * obj)
```

Передаёт управление Tf_PyRemovePythonOwnership с аргументами p, obj. Сам вызов записан как отдельная инструкция.

AST · строки 151–153

```
152 Вызывает Tf_PyRemovePythonOwnership(p, obj)
```

<a id="sym-762695"></a>

## Tf_PyDefHelpers::_PtrFromPython::_PtrFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 159 · function

```
Tf_PyDefHelpers::_PtrFromPython::_PtrFromPython()
```

AST · строки 159–162

```
160 Вызывает converter::registry::insert(&convertible, &construct, type_id<Ptr>())
```

<a id="sym-762696"></a>

## Tf_PyDefHelpers::_PtrFromPython::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 164 · function

```
void * Tf_PyDefHelpers::_PtrFromPython::convertible(PyObject * p)
```

AST · строки 164–170

```
165 Если (p == Py_None)
166   Возвращает p
167 Объявляет — void *result = converter::get_lvalue_from_python (p, converter::registered<Pointee>::converters);
169 Возвращает result
```

<a id="sym-762697"></a>

## Tf_PyDefHelpers::_PtrFromPython::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 172 · function

```
void Tf_PyDefHelpers::_PtrFromPython::construct(PyObject * source,converter::rvalue_from_python_stage1_data * data)
```

AST · строки 172–188

```
174 Объявляет — void* const storage = ((converter::rvalue_from_python_storage<Ptr>*) data)->storage.bytes;
177 Если (data->convertible == source)
178   Операция — new (storage) Ptr()
179 Иначе
180   Объявляет — Ptr ptr(static_cast<Pointee*>(data->convertible));
181   Операция — new (storage) Ptr(ptr)
182   Вызывает _PtrFromPythonConversionPolicy<Ptr>::Apply(ptr, source)
184   Если (ptr)
185     Вызывает Tf_PySetPythonIdentity(ptr, source)
187 Записывает в data->convertible значение storage
```

<a id="sym-762698"></a>

## Tf_PyDefHelpers::_AnyWeakPtrFromPython::_AnyWeakPtrFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 197 · function

```
Tf_PyDefHelpers::_AnyWeakPtrFromPython::_AnyWeakPtrFromPython()
```

AST · строки 197–200

```
198 Вызывает converter::registry::insert(&convertible, &construct, type_id<TfAnyWeakPtr>())
```

<a id="sym-762699"></a>

## Tf_PyDefHelpers::_AnyWeakPtrFromPython::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 202 · function

```
void * Tf_PyDefHelpers::_AnyWeakPtrFromPython::convertible(PyObject * p)
```

AST · строки 202–209

```
203 Если (p == Py_None)
204   Возвращает p
205 Объявляет — void *result = converter::get_lvalue_from_python (p, converter::registered <typename _PtrInterface<PtrType>::Pointee>::converters);
208 Возвращает result
```

<a id="sym-762700"></a>

## Tf_PyDefHelpers::_AnyWeakPtrFromPython::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 211 · function

```
void Tf_PyDefHelpers::_AnyWeakPtrFromPython::construct(PyObject * source,converter::rvalue_from_python_stage1_data * data)
```

AST · строки 211–226

```
213 Объявляет — void* const storage = ((converter::rvalue_from_python_storage <TfAnyWeakPtr>*)data)->storage.bytes;
216 Если (data->convertible == source)
217   Операция — new (storage) TfAnyWeakPtr()
218 Иначе
219   Операция — typedef typename _PtrInterface<PtrType>::Pointee T;
220   Объявляет — T *ptr = static_cast<T*>(data->convertible);
221   Объявляет — PtrType smartPtr(ptr);
222   Операция — new (storage) TfAnyWeakPtr(smartPtr)
225 Записывает в data->convertible значение storage
```

<a id="sym-762701"></a>

## Tf_PyDefHelpers::_ConstPtrToPython::_ConstPtrToPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 233 · function

```
Tf_PyDefHelpers::_ConstPtrToPython::_ConstPtrToPython()
```

AST · строки 233–235

```
234 Вызывает to_python_converter<ConstPtr, _ConstPtrToPython<Ptr> >()
```

<a id="sym-762702"></a>

## Tf_PyDefHelpers::_ConstPtrToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 236 · function

```
PyObject * Tf_PyDefHelpers::_ConstPtrToPython::convert(ConstPtr const & p)
```

AST · строки 236–238

```
237 Возвращает incref(object(TfConst_cast<NonConstPtr>(p)).ptr())
```

<a id="sym-762703"></a>

## Tf_PyDefHelpers::_PtrToPython::_PtrToPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 243 · function

```
Tf_PyDefHelpers::_PtrToPython::_PtrToPython()
```

AST · строки 243–245

```
244 Вызывает to_python_converter<Ptr, _PtrToPython<Ptr> >()
```

<a id="sym-762704"></a>

## Tf_PyDefHelpers::_PtrToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 246 · function

```
PyObject * Tf_PyDefHelpers::_PtrToPython::convert(Ptr const & p)
```

AST · строки 246–252

```
247 Объявляет — std::pair<PyObject*, bool> ret = TfMakePyPtr<Ptr>::Execute(p);
248 Если (ret.second)
249   Вызывает Tf_PySetPythonIdentity(p, ret.first)
251 Возвращает ret.first
```

<a id="sym-762705"></a>

## Tf_PyDefHelpers::_ConvertPtrToPython::_ConvertPtrToPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 257 · function

```
Tf_PyDefHelpers::_ConvertPtrToPython::_ConvertPtrToPython()
```

AST · строки 257–259

```
258 Вызывает to_python_converter<SrcPtr, _ConvertPtrToPython<SrcPtr, DstPtr> >()
```

<a id="sym-762706"></a>

## Tf_PyDefHelpers::_ConvertPtrToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 260 · function

```
PyObject * Tf_PyDefHelpers::_ConvertPtrToPython::convert(SrcPtr const & p)
```

AST · строки 260–263

```
261 Объявляет — DstPtr dst = p;
262 Возвращает incref(object(dst).ptr())
```

<a id="sym-762707"></a>

## Tf_PyDefHelpers::_PtrToPythonWrapper::Convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 275 · function

```
PyObject * Tf_PyDefHelpers::_PtrToPythonWrapper::Convert(void const * x)
```

AST · строки 275–289

```
277 Объявляет — Ptr const &p = *static_cast<Ptr const *>(x);
279 Объявляет — std::pair<PyObject*, bool> ret = TfMakePyPtr<Ptr>::Execute(p);
280 Если (ret.first == Py_None)
282   Вызывает Py_DECREF(ret.first)
283   Записывает в ret.first значение _originalConverter(x)
285 Если (ret.second)
286   Вызывает Tf_PySetPythonIdentity(p, ret.first)
288 Возвращает ret.first
```

<a id="sym-762708"></a>

## Tf_PyDefHelpers::WeakPtr::_RegisterConversions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 299 · function

```
void Tf_PyDefHelpers::WeakPtr::_RegisterConversions(Wrapper *,T *)
```

AST · строки 299–301

```
300 Вызывает _RegisterConversionsHelper<WrapperPtrType, Wrapper, T>()
```

<a id="sym-762709"></a>

## Tf_PyDefHelpers::WeakPtr::_RegisterConversionsHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 304 · function

```
void Tf_PyDefHelpers::WeakPtr::_RegisterConversionsHelper()
```

AST · строки 304–351

```
306 Операция — static_assert(std::is_same< typename _PtrInterface<WrapperPtrType>::Pointee, Wrapper>::value, "Pointee must be same type as Wrapper.");
311 Операция — typedef typename _PtrInterface<WrapperPtrType>::template Rebind<T>::Type PtrType;
315 Вызывает _PtrFromPython<PtrType>()
318 Вызывает _AnyWeakPtrFromPython<PtrType>()
321 Вызывает implicitly_convertible<PtrType, typename _PtrInterface<PtrType>::ConstPtr >()
325 Вызывает _ConstPtrToPython<PtrType>()
335 Объявляет — converter::registration *r = const_cast<converter::registration *> (converter::registry::query(type_id<WrapperPtrType>()));
337 Если (r)
338   Записывает в _PtrToPythonWrapper<WrapperPtrType>:: _originalConverter значение r->m_to_python
340   Записывает в r->m_to_python значение _PtrToPythonWrapper<WrapperPtrType>::Convert
341 Иначе
343   Вызывает TF_CODING_ERROR("No python registration for '%s'!", ArchGetDemangled(typeid(WrapperPtrType)).c_str())
348 Если (!std::is_same<Wrapper, T>::value)
349   Вызывает _PtrToPython<PtrType>()
```

<a id="sym-762710"></a>

## Tf_PyDefHelpers::WeakPtr::_AddAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 354 · function

```
void Tf_PyDefHelpers::WeakPtr::_AddAPI(CLS & c,Wrapper *,T *)
```

AST · строки 354–371

```
355 Операция — typedef typename _PtrInterface<PtrType>::template Rebind<T>::Type UnwrappedPtrType;
358 Вызывает c.add_property("expired", _IsPtrExpired<UnwrappedPtrType>, (const char *) "True if this object has expired, False otherwise.")
361 Вызывает c.def("__bool__", _IsPtrValid<UnwrappedPtrType>, (char const *) "True if this object has not expired.  False otherwise.")
364 Вызывает c.def("__eq__", _ArePtrsEqual<UnwrappedPtrType>, "Equality operator:  x == y")
366 Вызывает c.def("__ne__", _ArePtrsNotEqual<UnwrappedPtrType>, "Non-equality operator: x != y")
368 Вызывает c.def("__lt__", _ArePtrsLessThan<UnwrappedPtrType>, "Less than operator: x < y")
370 Вызывает c.def( TfTypePythonClass() )
```

<a id="sym-762711"></a>

## Tf_PyDefHelpers::WeakPtr::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 374 · function

```
void Tf_PyDefHelpers::WeakPtr::visit(CLS & c) const
```

AST · строки 374–388

```
375 Операция — typedef typename CLS::wrapped_type Type;
376 Операция — typedef typename CLS::metadata::held_type_arg PtrType;
377 Операция — static_assert(TF_SUPPORTS_WEAKPTR(Type), "Type must support TfWeakPtr.");
380 Вызывает _RegisterConversions<PtrType> ((Type *)0, detail::unwrap_wrapper((Type *)0))
384 Вызывает Tf_RegisterPythonObjectFinder<Type, PtrType>()
387 Вызывает _AddAPI<PtrType>(c, (Type *)0, detail::unwrap_wrapper((Type *)0))
```

<a id="sym-762712"></a>

## Tf_PyDefHelpers::RefAndWeakPtr::_AddAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 395 · function

```
void Tf_PyDefHelpers::RefAndWeakPtr::_AddAPI(Wrapper *,T *)
```

AST · строки 395–401

```
396 Вызывает _PtrFromPython<TfRefPtr<T> >()
397 Операция — typedef typename _PtrInterface<typename CLS::metadata::held_type>::template Rebind<T>::Type PtrType;
400 Вызывает _ConvertPtrToPython<TfRefPtr<T>, PtrType>()
```

<a id="sym-762713"></a>

## Tf_PyDefHelpers::RefAndWeakPtr::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyPtrHelpers.h, строка 404 · function

```
void Tf_PyDefHelpers::RefAndWeakPtr::visit(CLS & c) const
```

AST · строки 404–411

```
405 Операция — typedef typename CLS::wrapped_type Type;
406 Операция — static_assert(TF_SUPPORTS_REFPTR(Type), "Type must support TfRefPtr.");
409 Вызывает WeakPtr().visit(c)
410 Вызывает _AddAPI<CLS>((Type *)0, detail::unwrap_wrapper((Type *)0))
```

<a id="sym-762714"></a>

## Tf_PySequenceToListConverter::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 122 · function

```
bool Tf_PySequenceToListConverter::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–124

```
123 Возвращает true
```

<a id="sym-762715"></a>

## Tf_PySequenceToListConverter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 125 · function

```
PyObject * Tf_PySequenceToListConverter::operator ()(T seq) const
```

AST · строки 125–127

```
126 Возвращает pxr_boost::python::incref(TfPyCopySequenceToList(seq).ptr())
```

<a id="sym-762716"></a>

## Tf_PySequenceToListConverter::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 128 · function

```
PyTypeObject * Tf_PySequenceToListConverter::get_pytype()
```

Применяет унарный оператор & к PyList_Type и возвращает результат.

AST · строки 128–130

```
129 Возвращает &PyList_Type
```

<a id="sym-762717"></a>

## Tf_PySequenceToSetConverter::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 136 · function

```
bool Tf_PySequenceToSetConverter::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–138

```
137 Возвращает true
```

<a id="sym-762718"></a>

## Tf_PySequenceToSetConverter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 139 · function

```
PyObject * Tf_PySequenceToSetConverter::operator ()(T seq) const
```

AST · строки 139–141

```
140 Возвращает pxr_boost::python::incref(TfPyCopySequenceToSet(seq).ptr())
```

<a id="sym-762719"></a>

## Tf_PySequenceToSetConverter::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 142 · function

```
PyTypeObject * Tf_PySequenceToSetConverter::get_pytype()
```

Применяет унарный оператор & к PySet_Type и возвращает результат.

AST · строки 142–144

```
143 Возвращает &PySet_Type
```

<a id="sym-762720"></a>

## Tf_PyMapToDictionaryConverter::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 152 · function

```
bool Tf_PyMapToDictionaryConverter::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–154

```
153 Возвращает true
```

<a id="sym-762721"></a>

## Tf_PyMapToDictionaryConverter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 155 · function

```
PyObject * Tf_PyMapToDictionaryConverter::operator ()(T seq) const
```

AST · строки 155–157

```
156 Возвращает pxr_boost::python::incref(TfPyCopyMapToDictionary(seq).ptr())
```

<a id="sym-762722"></a>

## Tf_PyMapToDictionaryConverter::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 158 · function

```
PyTypeObject * Tf_PyMapToDictionaryConverter::get_pytype()
```

Применяет унарный оператор & к PyDict_Type и возвращает результат.

AST · строки 158–160

```
159 Возвращает &PyDict_Type
```

<a id="sym-762723"></a>

## Tf_PySequenceToTupleConverter::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 166 · function

```
bool Tf_PySequenceToTupleConverter::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–168

```
167 Возвращает true
```

<a id="sym-762724"></a>

## Tf_PySequenceToTupleConverter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 169 · function

```
PyObject * Tf_PySequenceToTupleConverter::operator ()(T seq) const
```

AST · строки 169–171

```
170 Возвращает pxr_boost::python::incref(TfPyCopySequenceToTuple(seq).ptr())
```

<a id="sym-762725"></a>

## Tf_PySequenceToTupleConverter::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 172 · function

```
PyTypeObject * Tf_PySequenceToTupleConverter::get_pytype()
```

Применяет унарный оператор & к PyTuple_Type и возвращает результат.

AST · строки 172–174

```
173 Возвращает &PyTuple_Type
```

<a id="sym-762726"></a>

## Tf_PyPairToTupleConverter::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 180 · function

```
bool Tf_PyPairToTupleConverter::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–182

```
181 Возвращает true
```

<a id="sym-762727"></a>

## Tf_PyPairToTupleConverter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 183 · function

```
PyObject * Tf_PyPairToTupleConverter::operator ()(PairType const & a) const
```

AST · строки 183–187

```
184 Объявляет — pxr_boost::python::tuple result = pxr_boost::python::make_tuple(a.first, a.second);
186 Возвращает pxr_boost::python::incref(result.ptr())
```

<a id="sym-762728"></a>

## Tf_PyPairToTupleConverter::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyResultConversions.h, строка 188 · function

```
PyTypeObject * Tf_PyPairToTupleConverter::get_pytype()
```

Применяет унарный оператор & к PyTuple_Type и возвращает результат.

AST · строки 188–190

```
189 Возвращает &PyTuple_Type
```

<a id="sym-762729"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySignatureExt.h, строка 34 · function

```
auto PXR_BOOST_NAMESPACE::python::detail::get_signature(Ret (TheCls::*)(Args...)&,void * =nullptr)
```

Границы Ctags · строки 34–36

```
35 Возвращает python::type_list<Ret, TheCls &, Args...>()
```

<a id="sym-762730"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySignatureExt.h, строка 38 · function

```
auto PXR_BOOST_NAMESPACE::python::detail::get_signature(Ret (TheCls::*)(Args...)const &,void * =nullptr)
```

Границы Ctags · строки 38–40

```
39 Возвращает python::type_list<Ret, TheCls &, Args...>()
```

<a id="sym-762731"></a>

## Tf_PySingleton::_DummyInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 31 · prototype

```
TF_API bp::object Tf_PySingleton::_DummyInit(bp::tuple const &,bp::dict const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-762732"></a>

## Tf_PySingleton::GetWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 35 · function

```
TfWeakPtr<T> Tf_PySingleton::GetWeakPtr(T & t)
```

Возвращает результат TfCreateWeakPtr с аргументами &t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает TfCreateWeakPtr(&t)
```

<a id="sym-762733"></a>

## Tf_PySingleton::GetWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 40 · function

```
TfWeakPtr<T> Tf_PySingleton::GetWeakPtr(T const & t)
```

AST · строки 40–43

```
42 Возвращает TfConst_cast<TfWeakPtr<T> >(TfCreateWeakPtr(&t))
```

<a id="sym-762734"></a>

## Tf_PySingleton::GetWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 46 · function

```
TfWeakPtr<T> Tf_PySingleton::GetWeakPtr(TfWeakPtr<T> const & t)
```

AST · строки 46–48

```
47 Возвращает t
```

<a id="sym-762735"></a>

## Tf_PySingleton::_GetSingletonWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 51 · function

```
PtrType Tf_PySingleton::_GetSingletonWeakPtr(bp::object const &)
```

AST · строки 51–54

```
52 Операция — typedef typename PtrType::DataType Singleton;
53 Возвращает GetWeakPtr(Singleton::GetInstance())
```

<a id="sym-762736"></a>

## Tf_PySingleton::_Repr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 57 · prototype

```
TF_API std::string Tf_PySingleton::_Repr(bp::object const & self,std::string const & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-762737"></a>

## Tf_PySingleton::Visitor::Visitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 60 · function

```
Tf_PySingleton::Visitor::Visitor()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-762738"></a>

## Tf_PySingleton::Visitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 64 · function

```
void Tf_PySingleton::Visitor::visit(CLS & c) const
```

AST · строки 64–74

```
65 Операция — typedef typename CLS::metadata::held_type PtrType;
68 Вызывает c.def(TfPyWeakPtr())
71 Вызывает c.def("__new__", _GetSingletonWeakPtr<PtrType>).staticmethod("__new__")
73 Вызывает c.def("__init__", bp::raw_function(_DummyInit))
```

<a id="sym-762739"></a>

## TfPySingleton

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pySingleton.h, строка 80 · prototype

```
TF_API Tf_PySingleton::Visitor TfPySingleton()
```

Реализация для этой записи пока не установлена.

<a id="sym-762740"></a>

## TfPyRegisterTraceFn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyTracing.h, строка 41 · prototype

```
TF_API TfPyTraceFnId TfPyRegisterTraceFn(TfPyTraceFn const & f)
```

Комментарий исходника

```
Register \a f as a python trace function.
It will be invoked for python tracing events. If python is not yet
initialized, the function will not be invoked until python is initialized.
```

<a id="sym-762741"></a>

## Tf_PyFabricateTraceEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyTracing.h, строка 44 · prototype

```
void Tf_PyFabricateTraceEvent(TfPyTraceInfo const & info)
```

Комментарий исходника

```
For internal use only.  Do not use.
```

<a id="sym-762742"></a>

## Tf_PyTracingPythonInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyTracing.h, строка 47 · prototype

```
void Tf_PyTracingPythonInitialized()
```

Комментарий исходника

```
For internal use only.  Do not use.
```

<a id="sym-762743"></a>

## TfPyIsInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 46 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API bool TfPyIsInitialized()
```

Комментарий исходника

```
Returns true if python is initialized.
```

<a id="sym-762744"></a>

## TfPyThrowIndexError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 51 · prototype

```
TF_API void TfPyThrowIndexError(const char * msg)
```

Комментарий исходника

```
Raises a Python \c IndexError with the given error \p msg and throws a
pxr_boost::python::error_already_set exception. Callers must hold the GIL
before calling this function.
```

<a id="sym-762745"></a>

## TfPyThrowIndexError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 54 · function

```
void TfPyThrowIndexError(std::string const & msg)
```

AST · строки 54–57

```
56 Вызывает TfPyThrowIndexError(msg.c_str())
```

<a id="sym-762746"></a>

## TfPyThrowRuntimeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 62 · prototype

```
TF_API void TfPyThrowRuntimeError(const char * msg)
```

Комментарий исходника

```
Raises a Python \c RuntimeError with the given error \p msg and throws a
pxr_boost::python::error_already_set exception. Callers must hold the GIL
before calling this function.
```

<a id="sym-762747"></a>

## TfPyThrowRuntimeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 65 · function

```
void TfPyThrowRuntimeError(std::string const & msg)
```

AST · строки 65–68

```
67 Вызывает TfPyThrowRuntimeError(msg.c_str())
```

<a id="sym-762748"></a>

## TfPyThrowStopIteration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 73 · prototype

```
TF_API void TfPyThrowStopIteration(const char * msg)
```

Комментарий исходника

```
Raises a Python \c StopIteration with the given error \p msg and throws a
pxr_boost::python::error_already_set exception. Callers must hold the GIL
before calling this function.
```

<a id="sym-762749"></a>

## TfPyThrowStopIteration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 76 · function

```
void TfPyThrowStopIteration(std::string const & msg)
```

AST · строки 76–79

```
78 Вызывает TfPyThrowStopIteration(msg.c_str())
```

<a id="sym-762750"></a>

## TfPyThrowKeyError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 84 · prototype

```
TF_API void TfPyThrowKeyError(const char * msg)
```

Комментарий исходника

```
Raises a Python \c KeyError with the given error \p msg and throws a
pxr_boost::python::error_already_set exception. Callers must hold the GIL
before calling this function.
```

<a id="sym-762751"></a>

## TfPyThrowKeyError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 87 · function

```
void TfPyThrowKeyError(std::string const & msg)
```

AST · строки 87–90

```
89 Вызывает TfPyThrowKeyError(msg.c_str())
```

<a id="sym-762752"></a>

## TfPyThrowValueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 95 · prototype

```
TF_API void TfPyThrowValueError(const char * msg)
```

Комментарий исходника

```
Raises a Python \c ValueError with the given error \p msg and throws a
pxr_boost::python::error_already_set exception. Callers must hold the GIL
before calling this function.
```

<a id="sym-762753"></a>

## TfPyThrowValueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 98 · function

```
void TfPyThrowValueError(std::string const & msg)
```

AST · строки 98–101

```
100 Вызывает TfPyThrowValueError(msg.c_str())
```

<a id="sym-762754"></a>

## TfPyThrowTypeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 106 · prototype

```
TF_API void TfPyThrowTypeError(const char * msg)
```

Комментарий исходника

```
Raises a Python \c TypeError with the given error \p msg and throws a
pxr_boost::python::error_already_set exception. Callers must hold the GIL
before calling this function.
```

<a id="sym-762755"></a>

## TfPyThrowTypeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 109 · function

```
void TfPyThrowTypeError(std::string const & msg)
```

AST · строки 109–112

```
111 Вызывает TfPyThrowTypeError(msg.c_str())
```

<a id="sym-762756"></a>

## TfPyIsNone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 115 · prototype

```
TF_API bool TfPyIsNone(pxr_boost::python::object const & obj)
```

Комментарий исходника

```
Return true iff \a obj is None.
```

<a id="sym-762757"></a>

## TfPyIsNone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 118 · prototype

```
TF_API bool TfPyIsNone(pxr_boost::python::handle<> const & obj)
```

Комментарий исходника

```
Return true iff \a obj is None.
```

<a id="sym-762758"></a>

## Tf_PyObjectError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 121 · prototype

```
TF_API void Tf_PyObjectError(bool printError)
```

Комментарий исходника

```
Helper for \c TfPyObject().
```

<a id="sym-762759"></a>

## TfPyObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 127 · function

```
pxr_boost::python::object TfPyObject(T const & t,bool complainOnFailure=true)
```

AST · строки 127–145

```
130 Если (!TfPyIsInitialized())
131   Вызывает TF_CODING_ERROR("Called TfPyObject without python being initialized!")
132   Вызывает TfPyInitialize()
135 Объявляет — TfPyLock pyLock;
139 Защищённый блок — try
140   Возвращает pxr_boost::python::object(t)
141   Обработчик исключения — catch (pxr_boost::python::error_already_set const &)
142     Вызывает Tf_PyObjectError(complainOnFailure)
143     Возвращает pxr_boost::python::object()
```

<a id="sym-762760"></a>

## TfPyObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 148 · function

```
pxr_boost::python::object TfPyObject(PyObject * t,bool complainOnFailure=true)
```

AST · строки 148–151

```
149 Объявляет — TfPyLock pyLock;
150 Возвращает pxr_boost::python::object(pxr_boost::python::handle<>(t))
```

<a id="sym-762761"></a>

## TfPyObjectRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 156 · prototype

```
TF_API std::string TfPyObjectRepr(pxr_boost::python::object const & t)
```

Комментарий исходника

```
Return repr(t).

Calls PyObject_Repr on the given python object.
```

<a id="sym-762762"></a>

## TfPyRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 163 · function

```
std::string TfPyRepr(T const & t)
```

AST · строки 163–168

```
164 Если (!TfPyIsInitialized())
165   Возвращает "<python not initialized>"
166 Объявляет — TfPyLock lock;
167 Возвращает TfPyObjectRepr(TfPyObject(t))
```

<a id="sym-762763"></a>

## TfPyRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 172 · function

```
std::string TfPyRepr(const std::vector<T> & v)
```

AST · строки 172–185

```
173 Объявляет — std::string result("[");
174 Объявляет — typename std::vector<T>::const_iterator i = v.begin();
175 Если (i != v.end())
176   Обновляет result операцией += с TfPyRepr(*i)
177   Операция — ++i
179 Цикл с условием — while (i != v.end())
180   Обновляет result операцией += с ", " + TfPyRepr(*i)
181   Операция — ++i
183 Обновляет result операцией += с "]"
184 Возвращает result
```

<a id="sym-762764"></a>

## TfPyEvaluate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 192 · prototype

```
TF_API pxr_boost::python::object TfPyEvaluate(std::string const & expr,pxr_boost::python::dict const & extraGlobals=pxr_boost::python::dict ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762765"></a>

## TfPyNormalizeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 200 · prototype

```
TF_API int64_t TfPyNormalizeIndex(int64_t index,uint64_t size,bool throwError=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-762766"></a>

## TfPyGetClassName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 203 · prototype

```
TF_API std::string TfPyGetClassName(pxr_boost::python::object const & obj)
```

Комментарий исходника

```
Return the name of the class of \a obj.
```

<a id="sym-762767"></a>

## TfPyGetClassObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 209 · prototype

```
TF_API pxr_boost::python::object TfPyGetClassObject(std::type_info const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-762768"></a>

## TfPyGetClassObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 215 · function

```
pxr_boost::python::object TfPyGetClassObject()
```

AST · строки 215–217

```
216 Возвращает TfPyGetClassObject(typeid(T))
```

<a id="sym-762769"></a>

## Tf_PyWrapOnceImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 221 · prototype

```
TF_API void Tf_PyWrapOnceImpl(pxr_boost::python::type_info const &,std::function<void ()> const &,bool *)
```

Реализация для этой записи пока не установлена.

<a id="sym-762770"></a>

## TfPyWrapOnce

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 234 · function

```
void TfPyWrapOnce(std::function<void ()> const & wrapFunc)
```

AST · строки 234–247

```
237 Если (!TfPyIsInitialized())
238   Завершает вызов без значения
241 Объявляет — static bool isTypeWrapped = false;
242 Если (isTypeWrapped)
243   Завершает вызов без значения
246 Вызывает Tf_PyWrapOnceImpl(pxr_boost::python::type_id<T>(), wrapFunc, &isTypeWrapped)
```

<a id="sym-762771"></a>

## Tf_PyLoadScriptModule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 254 · prototype

```
TF_API void Tf_PyLoadScriptModule(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-762772"></a>

## TfPyCopyMapToDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 258 · function

```
pxr_boost::python::dict TfPyCopyMapToDictionary(Map const & map)
```

AST · строки 258–264

```
259 Объявляет — TfPyLock lock;
260 Объявляет — pxr_boost::python::dict d;
261 Цикл — for (typename Map::const_iterator i = map.begin(); i != map.end(); ++i)
262   Записывает в d[i->first] значение i->second
263 Возвращает d
```

<a id="sym-762773"></a>

## TfPyCopySequenceToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 267 · function

```
pxr_boost::python::list TfPyCopySequenceToList(Seq const & seq)
```

AST · строки 267–274

```
268 Объявляет — TfPyLock lock;
269 Объявляет — pxr_boost::python::list l;
270 Цикл — for (typename Seq::const_iterator i = seq.begin(); i != seq.end(); ++i)
272   Вызывает l.append(*i)
273 Возвращает l
```

<a id="sym-762774"></a>

## TfPyCopySequenceToSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 281 · function

```
pxr_boost::python::object TfPyCopySequenceToSet(Seq const & seq)
```

AST · строки 281–294

```
282 Объявляет — TfPyLock lock;
283 Объявляет — pxr_boost::python::handle<> set{pxr_boost::python::allow_null(PySet_New(nullptr))};
284 Если (!set)
285   Вызывает pxr_boost::python::throw_error_already_set()
287 Перебор — for (auto const& item : seq)
288   Объявляет — pxr_boost::python::object obj(item);
289   Если (PySet_Add(set.get(), obj.ptr()) == -1)
290     Вызывает pxr_boost::python::throw_error_already_set()
293 Возвращает pxr_boost::python::object(set)
```

<a id="sym-762775"></a>

## TfPyCopySequenceToTuple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 297 · function

```
pxr_boost::python::tuple TfPyCopySequenceToTuple(Seq const & seq)
```

AST · строки 297–299

```
298 Возвращает pxr_boost::python::tuple(TfPyCopySequenceToList(seq))
```

<a id="sym-762776"></a>

## TfPyCopyBufferToByteArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 308 · prototype

```
TF_API pxr_boost::python::object TfPyCopyBufferToByteArray(const char * buffer,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-762777"></a>

## TfPyGetTraceback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 315 · prototype

```
TF_API std::vector<std::string> TfPyGetTraceback()
```

Реализация для этой записи пока не установлена.

<a id="sym-762778"></a>

## TfPySetenv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 339 · prototype

```
TF_API bool TfPySetenv(const std::string & name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-762779"></a>

## TfPyUnsetenv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 364 · prototype

```
TF_API bool TfPyUnsetenv(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-762780"></a>

## Tf_PyEvaluateWithErrorCheck

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 368 · prototype

```
TF_API bool Tf_PyEvaluateWithErrorCheck(const std::string & expr,pxr_boost::python::object * obj)
```

Комментарий исходника

```
Private helper method to TfPyEvaluateAndExtract.
```

<a id="sym-762781"></a>

## TfPyEvaluateAndExtract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 375 · function

```
bool TfPyEvaluateAndExtract(const std::string & expr,T * t)
```

AST · строки 375–399

```
377 Если (expr.empty())
378   Возвращает false
381 Объявляет — TfPyLock lock;
387 Объявляет — pxr_boost::python::object obj;
388 Если (!Tf_PyEvaluateWithErrorCheck(expr, &obj))
389   Возвращает false
391 Объявляет — pxr_boost::python::extract<T> extractor(obj);
393 Если (!extractor.check())
394   Возвращает false
396 Записывает в *t значение extractor()
398 Возвращает true
```

<a id="sym-762782"></a>

## TfPyPrintError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyUtils.h, строка 405 · prototype

```
TF_API void TfPyPrintError()
```

Реализация для этой записи пока не установлена.

<a id="sym-762783"></a>

## Tf_PyWrapContextManager::Tf_PyWrapContextManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 22 · prototype

```
Tf_PyWrapContextManager::Tf_PyWrapContextManager(const Tf_PyWrapContextManager &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762784"></a>

## Tf_PyWrapContextManager::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 24 · prototype

```
Tf_PyWrapContextManager & Tf_PyWrapContextManager::operator =(const Tf_PyWrapContextManager &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762785"></a>

## Tf_PyWrapContextManager::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 30 · function

```
This & Tf_PyWrapContextManager::GetInstance()
```

Границы Ctags · строки 30–32

```
31 Возвращает TfSingleton<This>::GetInstance()
```

<a id="sym-762786"></a>

## Tf_PyWrapContextManager::GetCurrentContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 34 · function

```
std::string Tf_PyWrapContextManager::GetCurrentContext() const
```

AST · строки 34–36

```
35 Возвращает _contextStack.empty() ? std::string() : _contextStack.back()
```

<a id="sym-762787"></a>

## Tf_PyWrapContextManager::PushContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 38 · function

```
void Tf_PyWrapContextManager::PushContext(std::string const & ctx)
```

Передаёт управление _contextStack.push_back с аргументами ctx. Сам вызов записан как отдельная инструкция.

AST · строки 38–40

```
39 Вызывает _contextStack.push_back(ctx)
```

<a id="sym-762788"></a>

## Tf_PyWrapContextManager::PopContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 42 · function

```
void Tf_PyWrapContextManager::PopContext()
```

Передаёт управление _contextStack.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает _contextStack.pop_back()
```

<a id="sym-762789"></a>

## Tf_PyWrapContextManager::Tf_PyWrapContextManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pyWrapContext.h, строка 48 · prototype

```
Tf_PyWrapContextManager::Tf_PyWrapContextManager()
```

Вхождение вызова · строки 48–48

```
48 В теле другой функции вызывается Tf_PyWrapContextManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-762790"></a>

## TfRefBase::TfRefBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 68 · function

```
TfRefBase::TfRefBase()
```

AST · строки 68–68

```
68 Инициализирует — : _refCount(1)
68 Пустое тело функции.
```

<a id="sym-762791"></a>

## TfRefBase::TfRefBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 72 · function

```
TfRefBase::TfRefBase(TfRefBase const &)
```

AST · строки 72–72

```
72 Инициализирует — : _refCount(1)
72 Пустое тело функции.
```

<a id="sym-762792"></a>

## TfRefBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 76 · function

```
TfRefBase & TfRefBase::operator =(TfRefBase const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 76–78

```
77 Возвращает *this
```

<a id="sym-762793"></a>

## TfRefBase::GetCurrentCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 81 · function

```
size_t TfRefBase::GetCurrentCount() const
```

AST · строки 81–85

```
84 Возвращает std::abs(_refCount.load(std::memory_order_relaxed))
```

<a id="sym-762794"></a>

## TfRefBase::IsUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 88 · function

```
bool TfRefBase::IsUnique() const
```

AST · строки 88–90

```
89 Возвращает GetCurrentCount() == 1
```

<a id="sym-762795"></a>

## TfRefBase::SetShouldInvokeUniqueChangedListener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 92 · function

```
void TfRefBase::SetShouldInvokeUniqueChangedListener(bool shouldCall)
```

AST · строки 92–100

```
93 Объявляет — int curValue = _refCount.load(std::memory_order_relaxed);
94 Цикл с условием — while ((curValue > 0 && shouldCall) || (curValue < 0 && !shouldCall))
96   Если (_refCount.compare_exchange_weak(curValue, -curValue))
97     Завершает вызов без значения
```

<a id="sym-762796"></a>

## TfRefBase::SetUniqueChangedListener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 102 · prototype

```
TF_API void TfRefBase::SetUniqueChangedListener(UniqueChangedListener listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-762797"></a>

## TfRefBase::~TfRefBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 108 · prototype

```
TF_API TfRefBase::~TfRefBase()
```

Комментарий исходника

```
Prohibit deletion through a TfRefBase pointer.
```

<a id="sym-762798"></a>

## TfRefBase::_GetRefCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 112 · function

```
std::atomic_int & TfRefBase::_GetRefCount() const
```

Границы Ctags · строки 112–114

```
113 Возвращает _refCount
```

<a id="sym-762799"></a>

## TfSimpleRefBase::~TfSimpleRefBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refBase.h, строка 141 · prototype

```
TF_API TfSimpleRefBase::~TfSimpleRefBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-762800"></a>

## Tf_RefPtrTracker_FirstRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 452 · function

```
void Tf_RefPtrTracker_FirstRef(const void *,const TfRefBase *,const void *)
```

AST · строки 452–452

```
452 Пустое тело функции.
```

<a id="sym-762801"></a>

## Tf_RefPtrTracker_LastRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 454 · function

```
void Tf_RefPtrTracker_LastRef(const void *,const TfRefBase *,const void *)
```

AST · строки 454–454

```
454 Пустое тело функции.
```

<a id="sym-762802"></a>

## Tf_RefPtrTracker_New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 456 · function

```
void Tf_RefPtrTracker_New(const void *,const TfRefBase *,const void *)
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-762803"></a>

## Tf_RefPtrTracker_Delete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 458 · function

```
void Tf_RefPtrTracker_Delete(const void *,const TfRefBase *,const void *)
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-762804"></a>

## Tf_RefPtrTracker_Assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 460 · function

```
void Tf_RefPtrTracker_Assign(const void *,const TfRefBase *,const TfRefBase *,const void *)
```

AST · строки 460–461

```
461 Пустое тело функции.
```

<a id="sym-762805"></a>

## Tf_RefPtr_UniqueChangedCounter::AddRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 468 · function

```
void Tf_RefPtr_UniqueChangedCounter::AddRef(TfRefBase const * refBase)
```

AST · строки 468–492

```
469 Если (ARCH_UNLIKELY(!refBase))
470   Завершает вызов без значения
472 Объявляет — const auto relaxed = std::memory_order_relaxed;
474 Объявляет — std::atomic_int &counter = refBase->_GetRefCount();
475 Объявляет — int prevCount = counter.load(relaxed);
476 Если (ARCH_UNLIKELY(prevCount < 0))
482   Если (prevCount != -1 && counter. compare_exchange_weak(prevCount, prevCount-1, relaxed))
484     Завершает вызов без значения
486   Вызывает _AddRefMaybeLocked(refBase, prevCount)
488 Иначе
490   Вызывает counter.fetch_add(1, relaxed)
```

<a id="sym-762806"></a>

## Tf_RefPtr_UniqueChangedCounter::RemoveRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 495 · function

```
bool Tf_RefPtr_UniqueChangedCounter::RemoveRef(TfRefBase const * refBase)
```

AST · строки 495–520

```
496 Если (ARCH_UNLIKELY(!refBase))
497   Возвращает false
499 Объявляет — const auto relaxed = std::memory_order_relaxed;
500 Объявляет — const auto release = std::memory_order_release;
502 Объявляет — std::atomic_int &counter = refBase->_GetRefCount();
503 Объявляет — int prevCount = counter.load(relaxed);
504 Если (ARCH_UNLIKELY(prevCount < 0))
510   Если (prevCount != -2 && counter. compare_exchange_weak(prevCount, prevCount+1, release))
512     Возвращает prevCount == -1
514   Возвращает _RemoveRefMaybeLocked(refBase, prevCount)
516 Иначе
518   Возвращает counter.fetch_sub(1, release) == 1
```

<a id="sym-762807"></a>

## Tf_RefPtr_UniqueChangedCounter::AddRefIfNonzero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 525 · prototype

```
TF_API bool Tf_RefPtr_UniqueChangedCounter::AddRefIfNonzero(TfRefBase const * refBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-762808"></a>

## Tf_RefPtr_UniqueChangedCounter::_AddRefMaybeLocked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 528 · prototype

```
TF_API void Tf_RefPtr_UniqueChangedCounter::_AddRefMaybeLocked(TfRefBase const * refBase,int prevCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-762809"></a>

## Tf_RefPtr_UniqueChangedCounter::_RemoveRefMaybeLocked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 531 · prototype

```
TF_API bool Tf_RefPtr_UniqueChangedCounter::_RemoveRefMaybeLocked(TfRefBase const * refBase,int prevCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-762810"></a>

## Tf_RefPtr_Counter::AddRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 539 · function

```
void Tf_RefPtr_Counter::AddRef(TfRefBase const * refBase)
```

AST · строки 539–544

```
540 Если (ARCH_UNLIKELY(!refBase))
541   Завершает вызов без значения
543 Вызывает refBase->_GetRefCount().fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-762811"></a>

## Tf_RefPtr_Counter::RemoveRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 547 · function

```
bool Tf_RefPtr_Counter::RemoveRef(TfRefBase const * refBase)
```

AST · строки 547–553

```
548 Если (ARCH_UNLIKELY(!refBase))
549   Возвращает false
551 Возвращает refBase->_GetRefCount() .fetch_sub(1, std::memory_order_release) == 1
```

<a id="sym-762812"></a>

## Tf_RefPtr_Counter::AddRefIfNonzero

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 558 · function

```
bool Tf_RefPtr_Counter::AddRefIfNonzero(TfRefBase const * refBase)
```

AST · строки 558–570

```
559 Если (ARCH_UNLIKELY(!refBase))
560   Возвращает false
562 Объявляет — auto &counter = refBase->_GetRefCount();
563 Объявляет — int prevCount = counter.load(std::memory_order_relaxed);
564 Цикл с условием — while (prevCount)
565   Если (counter.compare_exchange_weak(prevCount, prevCount+1))
566     Возвращает true
569 Возвращает false
```

<a id="sym-762813"></a>

## Tf_PostNullSmartPtrDereferenceFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 576 · prototype

```
TF_API void Tf_PostNullSmartPtrDereferenceFatalError(const TfCallContext &,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-762814"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 614 · function

```
TfRefPtr::TfRefPtr()
```

AST · строки 614–616

```
614 Инициализирует — : _refBase(nullptr)
615 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762815"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 624 · function

```
TfRefPtr::TfRefPtr(TfRefPtr<T> && p)
```

AST · строки 624–628

```
624 Инициализирует — : _refBase(p._refBase)
625 Записывает в p._refBase значение nullptr
626 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
627 Вызывает Tf_RefPtrTracker_Assign(&p, p._refBase, _refBase, _NullT)
```

<a id="sym-762816"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 633 · function

```
TfRefPtr::TfRefPtr(const TfRefPtr<T> & p)
```

AST · строки 633–636

```
633 Инициализирует — : _refBase(p._refBase)
634 Вызывает _AddRef()
635 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762817"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 642 · prototype

```
TfRefPtr::TfRefPtr(const TfWeakPtrFacade<X,U> & p,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * =0)
```

Комментарий исходника

```
Initializes \c *this to point at \p gp's object.

Increments \p gp's object's reference count.
```

<a id="sym-762818"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 693 · function

```
TfRefPtr::TfRefPtr(U * ptr,typename std::enable_if<std::is_convertible<U *,T * >::value>::type * =nullptr)
```

AST · строки 693–700

```
695 Инициализирует — : _refBase(ptr)
698 Вызывает _AddRef()
699 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762819"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 703 · function

```
TfRefPtr::TfRefPtr(TfNullPtrType)
```

AST · строки 703–706

```
703 Инициализирует — : _refBase(nullptr)
705 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762820"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 709 · function

```
TfRefPtr::TfRefPtr(std::nullptr_t)
```

AST · строки 709–712

```
709 Инициализирует — : _refBase(nullptr)
711 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762821"></a>

## TfRefPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 732 · function

```
TfRefPtr<T> & TfRefPtr::operator =(const TfRefPtr<T> & p)
```

Границы Ctags · строки 732–751

```
743 Вызывает Tf_RefPtrTracker_Assign(this, p._refBase, _refBase, _NullT)
745 Объявляет — const TfRefBase* tmp = _refBase;
746 Записывает в _refBase значение p._refBase
748 Вызывает p._AddRef()
749 Вызывает _RemoveRef(tmp)
750 Возвращает *this
```

<a id="sym-762822"></a>

## TfRefPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 759 · function

```
TfRefPtr<T> & TfRefPtr::operator =(TfRefPtr<T> && p)
```

Границы Ctags · строки 759–770

```
761 Вызывает Tf_RefPtrTracker_Assign(this, p._refBase, _refBase, _NullT)
762 Вызывает Tf_RefPtrTracker_Assign(&p, nullptr, p._refBase, _NullT)
764 Объявляет — const TfRefBase* tmp = _refBase;
765 Записывает в _refBase значение p._refBase
766 Записывает в p._refBase значение nullptr
768 Вызывает _RemoveRef(tmp)
769 Возвращает *this
```

<a id="sym-762823"></a>

## TfRefPtr::~TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 776 · function

```
TfRefPtr::~TfRefPtr()
```

AST · строки 776–779

```
777 Вызывает Tf_RefPtrTracker_Delete(this, _refBase, _NullT)
778 Вызывает _RemoveRef(_refBase)
```

<a id="sym-762824"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 792 · function

```
TfRefPtr::TfRefPtr(const TfRefPtr<U> & p)
```

AST · строки 792–796

```
792 Инициализирует — : _refBase(p._refBase)
793 Операция — static_assert(std::is_convertible<U*, T*>::value, "");
794 Вызывает _AddRef()
795 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762825"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 811 · function

```
TfRefPtr::TfRefPtr(TfRefPtr<U> && p)
```

AST · строки 811–816

```
811 Инициализирует — : _refBase(p._refBase)
812 Операция — static_assert(std::is_convertible<U*, T*>::value, "");
813 Записывает в p._refBase значение nullptr
814 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
815 Вызывает Tf_RefPtrTracker_Assign(&p, p._refBase, _refBase, _NullT)
```

<a id="sym-762826"></a>

## TfRefPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 831 · function

```
TfRefPtr<T> & TfRefPtr::operator =(const TfRefPtr<U> & p)
```

Границы Ctags · строки 831–840

```
832 Операция — static_assert(std::is_convertible<U*, T*>::value, "");
834 Вызывает Tf_RefPtrTracker_Assign(this, p._refBase, _refBase, _NullT)
835 Объявляет — const TfRefBase* tmp = _refBase;
836 Записывает в _refBase значение p._GetData()
837 Вызывает p._AddRef()
838 Вызывает _RemoveRef(tmp)
839 Возвращает *this
```

<a id="sym-762827"></a>

## TfRefPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 856 · function

```
TfRefPtr<T> & TfRefPtr::operator =(TfRefPtr<U> && p)
```

Границы Ctags · строки 856–866

```
857 Операция — static_assert(std::is_convertible<U*, T*>::value, "");
859 Вызывает Tf_RefPtrTracker_Assign(this, p._refBase, _refBase, _NullT)
860 Вызывает Tf_RefPtrTracker_Assign(&p, nullptr, p._refBase, _NullT)
861 Объявляет — const TfRefBase* tmp = _refBase;
862 Записывает в _refBase значение p._GetData()
863 Записывает в p._refBase значение nullptr
864 Вызывает _RemoveRef(tmp)
865 Возвращает *this
```

<a id="sym-762828"></a>

## TfRefPtr::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 875 · function

```
decltype(std::declval<T * > ()==std::declval<U * > (),bool ()) TfRefPtr::operator ==(const TfRefPtr<U> & p) const
```

Результат определяет оператор == для левого операнда _refBase и правого операнда p._refBase.

AST · строки 875–878

```
877 Возвращает _refBase == p._refBase
```

<a id="sym-762829"></a>

## TfRefPtr::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 886 · function

```
decltype(std::declval<T * > ()!=std::declval<U * > (),bool ()) TfRefPtr::operator !=(const TfRefPtr<U> & p) const
```

Результат определяет оператор != для левого операнда _refBase и правого операнда p._refBase.

AST · строки 886–889

```
888 Возвращает _refBase != p._refBase
```

<a id="sym-762830"></a>

## TfRefPtr::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 898 · function

```
decltype(std::declval<T * > ()<std::declval<U * > (),bool ()) TfRefPtr::operator <(const TfRefPtr<U> & p) const
```

Результат определяет оператор < для левого операнда _refBase и правого операнда p._refBase.

AST · строки 898–901

```
900 Возвращает _refBase < p._refBase
```

<a id="sym-762831"></a>

## TfRefPtr::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 906 · function

```
decltype(std::declval<T * > ()> std::declval<U * > (),bool ()) TfRefPtr::operator >(const TfRefPtr<U> & p) const
```

Результат определяет оператор > для левого операнда _refBase и правого операнда p._refBase.

AST · строки 906–909

```
908 Возвращает _refBase > p._refBase
```

<a id="sym-762832"></a>

## TfRefPtr::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 914 · function

```
decltype(std::declval<T * > ()<=std::declval<U * > (),bool ()) TfRefPtr::operator <=(const TfRefPtr<U> & p) const
```

Результат определяет оператор <= для левого операнда _refBase и правого операнда p._refBase.

AST · строки 914–917

```
916 Возвращает _refBase <= p._refBase
```

<a id="sym-762833"></a>

## TfRefPtr::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 922 · function

```
decltype(std::declval<T * > ()>=std::declval<U * > (),bool ()) TfRefPtr::operator >=(const TfRefPtr<U> & p) const
```

Результат определяет оператор >= для левого операнда _refBase и правого операнда p._refBase.

AST · строки 922–925

```
924 Возвращает _refBase >= p._refBase
```

<a id="sym-762834"></a>

## TfRefPtr::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 928 · function

```
T * TfRefPtr::operator ->() const
```

AST · строки 928–934

```
929 Если (_refBase)
930   Возвращает static_cast<T*>(const_cast<TfRefBase*>(_refBase))
932 Вызывает Tf_PostNullSmartPtrDereferenceFatalError( TF_CALL_CONTEXT, typeid(TfRefPtr).name())
```

<a id="sym-762835"></a>

## TfRefPtr::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 937 · function

```
T & TfRefPtr::operator *() const
```

Границы Ctags с фрагментами · строки 937–939

```
938 Возвращает *operator->()
```

<a id="sym-762836"></a>

## TfRefPtr::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 946 · function

```
TfRefPtr::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 946–948

```
947 Возвращает _refBase ? &TfRefPtr::_refBase : nullptr
```

<a id="sym-762837"></a>

## TfRefPtr::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 951 · function

```
bool TfRefPtr::operator !() const
```

Результат определяет оператор == для левого операнда _refBase и правого операнда nullptr.

AST · строки 951–953

```
952 Возвращает _refBase == nullptr
```

<a id="sym-762838"></a>

## TfRefPtr::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 959 · function

```
void TfRefPtr::swap(TfRefPtr & other)
```

AST · строки 959–963

```
960 Вызывает Tf_RefPtrTracker_Assign(this, other._refBase, _refBase, _NullT)
961 Вызывает Tf_RefPtrTracker_Assign(&other, _refBase, other._refBase, _NullT)
962 Вызывает std::swap(_refBase, other._refBase)
```

<a id="sym-762839"></a>

## TfRefPtr::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 967 · function

```
void TfRefPtr::Reset()
```

AST · строки 967–969

```
968 Записывает в *this значение TfNullPtr
```

<a id="sym-762840"></a>

## get_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 979 · function

```
T * get_pointer(TfRefPtr const & p)
```

AST · строки 979–981

```
980 Возвращает static_cast<T *>(const_cast<TfRefBase *>(p._refBase))
```

<a id="sym-762841"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 987 · function

```
TfRefPtr::TfRefPtr(T * ptr,_CreateRefPtr)
```

AST · строки 987–993

```
988 Инициализирует — : _refBase(ptr)
991 Вызывает Tf_RefPtrTracker_FirstRef(this, _refBase, _NullT)
992 Вызывает Tf_RefPtrTracker_New(this, _refBase, _NullT)
```

<a id="sym-762842"></a>

## TfRefPtr::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1075 · function

```
T * TfRefPtr::_GetData() const
```

AST · строки 1075–1077

```
1076 Возвращает static_cast<T*>(const_cast<TfRefBase*>(_refBase))
```

<a id="sym-762843"></a>

## TfRefPtr::_AddRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1089 · function

```
void TfRefPtr::_AddRef() const
```

Передаёт управление _Counter::AddRef с аргументами _refBase. Сам вызов записан как отдельная инструкция.

AST · строки 1089–1091

```
1090 Вызывает _Counter::AddRef(_refBase)
```

<a id="sym-762844"></a>

## TfRefPtr::_RemoveRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1093 · function

```
void TfRefPtr::_RemoveRef(const TfRefBase * ptr) const
```

AST · строки 1093–1098

```
1094 Если (_Counter::RemoveRef(ptr))
1095   Вызывает Tf_RefPtrTracker_LastRef(this, ptr, _NullT)
1096   Операция — delete ptr
```

<a id="sym-762845"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1123 · function

```
bool operator ==(const TfRefPtr<T> & p,std::nullptr_t)
```

Возвращает результат применения оператора ! к p.

AST · строки 1123–1126

```
1125 Возвращает !p
```

<a id="sym-762846"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1128 · function

```
bool operator ==(std::nullptr_t,const TfRefPtr<T> & p)
```

Возвращает результат применения оператора ! к p.

AST · строки 1128–1131

```
1130 Возвращает !p
```

<a id="sym-762847"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1134 · function

```
bool operator !=(const TfRefPtr<T> & p,std::nullptr_t)
```

AST · строки 1134–1137

```
1136 Возвращает !(p == nullptr)
```

<a id="sym-762848"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1139 · function

```
bool operator !=(std::nullptr_t,const TfRefPtr<T> & p)
```

AST · строки 1139–1142

```
1141 Возвращает !(nullptr == p)
```

<a id="sym-762849"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1145 · function

```
bool operator <(const TfRefPtr<T> & p,std::nullptr_t)
```

AST · строки 1145–1148

```
1147 Возвращает std::less<const TfRefBase *>()(get_pointer(p), nullptr)
```

<a id="sym-762850"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1150 · function

```
bool operator <(std::nullptr_t,const TfRefPtr<T> & p)
```

AST · строки 1150–1153

```
1152 Возвращает std::less<const TfRefBase *>()(nullptr, get_pointer(p))
```

<a id="sym-762851"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1156 · function

```
bool operator <=(const TfRefPtr<T> & p,std::nullptr_t)
```

AST · строки 1156–1159

```
1158 Возвращает !(nullptr < p)
```

<a id="sym-762852"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1161 · function

```
bool operator <=(std::nullptr_t,const TfRefPtr<T> & p)
```

AST · строки 1161–1164

```
1163 Возвращает !(p < nullptr)
```

<a id="sym-762853"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1167 · function

```
bool operator >(const TfRefPtr<T> & p,std::nullptr_t)
```

Результат определяет оператор < для левого операнда nullptr и правого операнда p.

AST · строки 1167–1170

```
1169 Возвращает nullptr < p
```

<a id="sym-762854"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1172 · function

```
bool operator >(std::nullptr_t,const TfRefPtr<T> & p)
```

Результат определяет оператор < для левого операнда p и правого операнда nullptr.

AST · строки 1172–1175

```
1174 Возвращает p < nullptr
```

<a id="sym-762855"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1178 · function

```
bool operator >=(const TfRefPtr<T> & p,std::nullptr_t)
```

AST · строки 1178–1181

```
1180 Возвращает !(p < nullptr)
```

<a id="sym-762856"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1183 · function

```
bool operator >=(std::nullptr_t,const TfRefPtr<T> & p)
```

AST · строки 1183–1186

```
1185 Возвращает !(nullptr < p)
```

<a id="sym-762857"></a>

## TfCreateRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1190 · function

```
TfRefPtr<T> TfCreateRefPtr(T * ptr)
```

AST с фрагментами · строки 1190–1192

```
1191 Возвращает TfRefPtr<T>(ptr, typename TfRefPtr<T>::_CreateRefPtr())
```

<a id="sym-762858"></a>

## TfTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1196 · function

```
const std::type_info & TfTypeid(const TfRefPtr<T> & ptr)
```

AST · строки 1196–1202

```
1198 Если (ARCH_UNLIKELY(!ptr._refBase))
1199   Вызывает TF_FATAL_ERROR("called TfTypeid on NULL TfRefPtr")
1201 Возвращает typeid(*ptr._GetData())
```

<a id="sym-762859"></a>

## TfDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1207 · function

```
TfRefPtr<typename D::DataType> TfDynamic_cast(const TfRefPtr<T> & ptr)
```

AST · строки 1207–1211

```
1209 Операция — typedef TfRefPtr<typename D::DataType> RefPtr;
1210 Возвращает RefPtr(dynamic_cast<typename D::DataType*>(ptr._GetData()))
```

<a id="sym-762860"></a>

## TfSafeDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1216 · function

```
TfRefPtr<typename D::DataType> TfSafeDynamic_cast(const TfRefPtr<T> & ptr)
```

AST · строки 1216–1220

```
1218 Операция — typedef TfRefPtr<typename D::DataType> RefPtr;
1219 Возвращает RefPtr(TfSafeDynamic_cast<typename D::DataType*>(ptr._GetData()))
```

<a id="sym-762861"></a>

## TfStatic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1225 · function

```
TfRefPtr<typename D::DataType> TfStatic_cast(const TfRefPtr<T> & ptr)
```

AST · строки 1225–1229

```
1227 Операция — typedef TfRefPtr<typename D::DataType> RefPtr;
1228 Возвращает RefPtr(static_cast<typename D::DataType*>(ptr._GetData()))
```

<a id="sym-762862"></a>

## TfConst_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1234 · function

```
TfRefPtr<typename T::DataType> TfConst_cast(const TfRefPtr<const typename T::DataType> & ptr)
```

AST · строки 1234–1240

```
1238 Операция — typedef TfRefPtr<typename T::DataType> NonConstRefPtr;
1239 Возвращает *((NonConstRefPtr*)(&ptr))
```

<a id="sym-762863"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1247 · prototype

```
TfRefPtr::TfRefPtr()
```

[Разбор связанной реализации](symbols-0763.md#sym-762814)

<a id="sym-762864"></a>

## TfRefPtr::TfRefPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1253 · prototype

```
TfRefPtr::TfRefPtr()
```

[Разбор связанной реализации](symbols-0763.md#sym-762814)

<a id="sym-762865"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1258 · function

```
T * TfTypeFunctions::GetRawPtr(const TfRefPtr<T> & t)
```

AST с фрагментами · строки 1258–1260

```
1259 Возвращает t.operator-> ()
```

<a id="sym-762866"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1262 · function

```
TfRefPtr<T> TfTypeFunctions::ConstructFromRawPtr(T * ptr)
```

AST · строки 1262–1264

```
1263 Возвращает TfRefPtr<T>(ptr)
```

<a id="sym-762867"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1266 · function

```
bool TfTypeFunctions::IsNull(const TfRefPtr<T> & t)
```

Возвращает результат применения оператора ! к t.

AST · строки 1266–1268

```
1267 Возвращает !t
```

<a id="sym-762868"></a>

## TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1270 · function

```
void TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address()
```

AST · строки 1270–1270

```
1270 Пустое тело функции.
```

<a id="sym-762869"></a>

## TfTypeFunctions::Class_Object_MUST_Not_Be_Const

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1271 · function

```
void TfTypeFunctions::Class_Object_MUST_Not_Be_Const()
```

AST · строки 1271–1271

```
1271 Пустое тело функции.
```

<a id="sym-762870"></a>

## TfTypeFunctions::GetRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1276 · function

```
const T * TfTypeFunctions::GetRawPtr(const TfRefPtr<const T> & t)
```

AST с фрагментами · строки 1276–1278

```
1277 Возвращает t.operator-> ()
```

<a id="sym-762871"></a>

## TfTypeFunctions::ConstructFromRawPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1280 · function

```
TfRefPtr<const T> TfTypeFunctions::ConstructFromRawPtr(T * ptr)
```

AST · строки 1280–1282

```
1281 Возвращает TfRefPtr<const T>(ptr)
```

<a id="sym-762872"></a>

## TfTypeFunctions::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1284 · function

```
bool TfTypeFunctions::IsNull(const TfRefPtr<const T> & t)
```

Возвращает результат применения оператора ! к t.

AST · строки 1284–1286

```
1285 Возвращает !t
```

<a id="sym-762873"></a>

## TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1288 · function

```
void TfTypeFunctions::Class_Object_MUST_Be_Passed_By_Address()
```

AST · строки 1288–1288

```
1288 Пустое тело функции.
```

<a id="sym-762874"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1297 · function

```
void swap(TfRefPtr<T> & lhs,TfRefPtr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1297–1300

```
1299 Вызывает lhs.swap(rhs)
```

<a id="sym-762875"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1304 · function

```
size_t hash_value(const TfRefPtr<T> & ptr)
```

AST · строки 1304–1307

```
1306 Возвращает TfHash()(ptr)
```

<a id="sym-762876"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtr.h, строка 1311 · function

```
void TfHashAppend(HashState & h,const TfRefPtr<T> & ptr)
```

AST · строки 1311–1314

```
1313 Вызывает h.Append(get_pointer(ptr))
```

<a id="sym-762877"></a>

## TfRefPtrTracker::TfRefPtrTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 80 · prototype

```
TfRefPtrTracker::TfRefPtrTracker(const TfRefPtrTracker &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762878"></a>

## TfRefPtrTracker::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 81 · prototype

```
TfRefPtrTracker & TfRefPtrTracker::operator =(const TfRefPtrTracker &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762879"></a>

## TfRefPtrTracker::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 85 · function

```
TF_API TfRefPtrTracker & TfRefPtrTracker::GetInstance()
```

Границы Ctags · строки 85–88

```
87 Возвращает TfSingleton<TfRefPtrTracker>::GetInstance()
```

<a id="sym-762880"></a>

## TfRefPtrTracker::GetStackTraceMaxDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 92 · prototype

```
TF_API size_t TfRefPtrTracker::GetStackTraceMaxDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-762881"></a>

## TfRefPtrTracker::SetStackTraceMaxDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 96 · prototype

```
TF_API void TfRefPtrTracker::SetStackTraceMaxDepth(size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-762882"></a>

## TfRefPtrTracker::GetWatchedCounts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 121 · prototype

```
TF_API WatchedCounts TfRefPtrTracker::GetWatchedCounts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-762883"></a>

## TfRefPtrTracker::GetAllTraces

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 125 · prototype

```
TF_API OwnerTraces TfRefPtrTracker::GetAllTraces() const
```

Реализация для этой записи пока не установлена.

<a id="sym-762884"></a>

## TfRefPtrTracker::ReportAllWatchedCounts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 130 · prototype

```
TF_API void TfRefPtrTracker::ReportAllWatchedCounts(std::ostream & stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762885"></a>

## TfRefPtrTracker::ReportAllTraces

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 134 · prototype

```
TF_API void TfRefPtrTracker::ReportAllTraces(std::ostream & stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762886"></a>

## TfRefPtrTracker::ReportTracesForWatched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 138 · prototype

```
TF_API void TfRefPtrTracker::ReportTracesForWatched(std::ostream & stream,const TfRefBase * watched) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762887"></a>

## TfRefPtrTracker::WatchNone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 146 · function

```
bool TfRefPtrTracker::WatchNone(const void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–149

```
148 Возвращает false
```

<a id="sym-762888"></a>

## TfRefPtrTracker::WatchAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 153 · function

```
bool TfRefPtrTracker::WatchAll(const void *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-762889"></a>

## TfRefPtrTracker::TfRefPtrTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 159 · prototype

```
TfRefPtrTracker::TfRefPtrTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-762890"></a>

## TfRefPtrTracker::~TfRefPtrTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 160 · prototype

```
TfRefPtrTracker::~TfRefPtrTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-762891"></a>

## TfRefPtrTracker::_Watch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 163 · prototype

```
void TfRefPtrTracker::_Watch(const TfRefBase * obj)
```

Комментарий исходника

```
Start watching \p obj.  Only watched objects are traced.
```

<a id="sym-762892"></a>

## TfRefPtrTracker::_Unwatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 166 · prototype

```
void TfRefPtrTracker::_Unwatch(const TfRefBase * obj)
```

Комментарий исходника

```
Stop watching \p obj.  Existing traces for \p obj are kept.
```

<a id="sym-762893"></a>

## TfRefPtrTracker::_AddTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 170 · prototype

```
void TfRefPtrTracker::_AddTrace(const void * owner,const TfRefBase * obj,TraceType=Add)
```

Комментарий исходника

```
Add a trace for a new owner \p owner of object \p obj if \p obj
is being watched.
```

<a id="sym-762894"></a>

## TfRefPtrTracker::_RemoveTraces

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 173 · prototype

```
void TfRefPtrTracker::_RemoveTraces(const void * owner)
```

Комментарий исходника

```
Remove traces for owner \p owner.
```

<a id="sym-762895"></a>

## TF_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 187 · prototype

```
TF_API_TEMPLATE_CLASS(TfSingleton<TfRefPtrTracker>)
```

[Одноимённые определения макроса](macros.md#macro-1861)

<a id="sym-762896"></a>

## Tf_RefPtrTrackerUtil::Watch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 193 · function

```
void Tf_RefPtrTrackerUtil::Watch(const TfRefBase * obj)
```

AST · строки 193–196

```
195 Вызывает TfRefPtrTracker::GetInstance()._Watch(obj)
```

<a id="sym-762897"></a>

## Tf_RefPtrTrackerUtil::Unwatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 199 · function

```
void Tf_RefPtrTrackerUtil::Unwatch(const TfRefBase * obj)
```

AST · строки 199–202

```
201 Вызывает TfRefPtrTracker::GetInstance()._Unwatch(obj)
```

<a id="sym-762898"></a>

## Tf_RefPtrTrackerUtil::AddTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 206 · function

```
void Tf_RefPtrTrackerUtil::AddTrace(const void * owner,const TfRefBase * obj,TfRefPtrTracker::TraceType type=TfRefPtrTracker::Add)
```

AST · строки 206–210

```
209 Вызывает TfRefPtrTracker::GetInstance()._AddTrace(owner, obj, type)
```

<a id="sym-762899"></a>

## Tf_RefPtrTrackerUtil::RemoveTraces

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/refPtrTracker.h, строка 213 · function

```
void Tf_RefPtrTrackerUtil::RemoveTraces(const void * owner)
```

AST · строки 213–216

```
215 Вызывает TfRefPtrTracker::GetInstance()._RemoveTraces(owner)
```

<a id="sym-762900"></a>

## TfRegTest::Main

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/regTest.h, строка 89 · function

```
int TfRegTest::Main(int argc,char * argv[])
```

AST · строки 89–91

```
90 Возвращает GetInstance()._Main(argc, argv)
```

<a id="sym-762901"></a>

## TfRegTest::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/regTest.h, строка 94 · prototype

```
TF_API TfRegTest & TfRegTest::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-762902"></a>

## TfRegTest::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/regTest.h, строка 107 · prototype

```
TF_API bool TfRegTest::Register(const char * name,RegFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-762903"></a>

## TfRegTest::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/regTest.h, строка 109 · prototype

```
TF_API bool TfRegTest::Register(const char * name,RegFuncWithArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-762904"></a>

## TfRegTest::_Main

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/regTest.h, строка 114 · prototype

```
TF_API int TfRegTest::_Main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-762905"></a>

## TfRegTest::_PrintTestNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/regTest.h, строка 116 · prototype

```
void TfRegTest::_PrintTestNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-762906"></a>

## TfRegistryManager::TfRegistryManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 32 · prototype

```
TfRegistryManager::TfRegistryManager(const TfRegistryManager &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762907"></a>

## TfRegistryManager::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 33 · prototype

```
TfRegistryManager & TfRegistryManager::operator =(const TfRegistryManager &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762908"></a>

## TfRegistryManager::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 41 · prototype

```
TF_API TfRegistryManager & TfRegistryManager::GetInstance()
```

Комментарий исходника

```
Return the singleton \c TfRegistryManager instance.
```

<a id="sym-762909"></a>

## TfRegistryManager::SubscribeTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 51 · function

```
void TfRegistryManager::SubscribeTo()
```

AST · строки 51–53

```
52 Вызывает _SubscribeTo(typeid(T))
```

<a id="sym-762910"></a>

## TfRegistryManager::UnsubscribeFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 60 · function

```
void TfRegistryManager::UnsubscribeFrom()
```

AST · строки 60–62

```
61 Вызывает _UnsubscribeFrom(typeid(T))
```

<a id="sym-762911"></a>

## TfRegistryManager::AddFunctionForUnload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 84 · prototype

```
TF_API bool TfRegistryManager::AddFunctionForUnload(const UnloadFunctionType &)
```

Комментарий исходника

```
Add an action to be performed at code unload time.

When a \c TF_REGISTRY_FUNCTION() is run, it often needs to register an
inverse action to be taken when the code containing that function is
unloaded.  For example, a plugin that adds information to a registry
will typically want to remove that information when the registry is
unloaded.

Calling \c AddFunctionForUnload() requests that the given function be
run if the code from which the function is called is unloaded.
However, this is detectable only if this call is made from within the
call chain of some \c TF_REGISTRY_FUNCTION() function.  In this case,
\c AddFunctionForUnload() returns true.  Otherwise, false is returned
and the function is never run.

Note however that by default, no unload functions are run when code is
being unloaded because exit() has been called.  This is an
optimization, because most registries don't need to be deconstructed
at exit time. This behavior can be changed by calling \c
RunUnloadersAtExit().
```

<a id="sym-762912"></a>

## TfRegistryManager::RunUnloadersAtExit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 96 · prototype

```
TF_API void TfRegistryManager::RunUnloadersAtExit()
```

Комментарий исходника

```
Run unload functions program exit time.

The functions added by \c AddFunctionForUnload() are normally not run
when a program exits.  For debugging purposes (e.g. checking for
memory leaks) it may be desirable to run the functions even at program
exit time.  This call will force functions to be run at program exit
time.

Note that this call does not cause construction of the singleton \c
TfRegistryManager object if it does not already exist.
```

<a id="sym-762913"></a>

## TfRegistryManager::TfRegistryManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 99 · prototype

```
TF_API TfRegistryManager::TfRegistryManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-762914"></a>

## TfRegistryManager::~TfRegistryManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 100 · prototype

```
TF_API TfRegistryManager::~TfRegistryManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-762915"></a>

## TfRegistryManager::_SubscribeTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 102 · prototype

```
TF_API void TfRegistryManager::_SubscribeTo(const std::type_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-762916"></a>

## TfRegistryManager::_UnsubscribeFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 103 · prototype

```
TF_API void TfRegistryManager::_UnsubscribeFrom(const std::type_info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-762917"></a>

## Tf_RegistryInitCtor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 106 · prototype

```
TF_API void Tf_RegistryInitCtor(char const * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-762918"></a>

## Tf_RegistryInitDtor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 107 · prototype

```
TF_API void Tf_RegistryInitDtor(char const * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-762919"></a>

## __anon06c6915b0111::Tf_RegistryStaticInit::Tf_RegistryStaticInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 111 · function

```
__anon06c6915b0111::Tf_RegistryStaticInit::Tf_RegistryStaticInit()
```

AST · строки 111–113

```
112 Вызывает Tf_RegistryInitCtor(TF_PP_STRINGIZE(MFB_ALT_PACKAGE_NAME))
```

<a id="sym-762920"></a>

## __anon06c6915b0111::Tf_RegistryStaticInit::~Tf_RegistryStaticInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 114 · function

```
__anon06c6915b0111::Tf_RegistryStaticInit::~Tf_RegistryStaticInit()
```

AST · строки 114–116

```
115 Вызывает Tf_RegistryInitDtor(TF_PP_STRINGIZE(MFB_ALT_PACKAGE_NAME))
```

<a id="sym-762921"></a>

## Tf_RegistryInit::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 125 · prototype

```
TF_API void Tf_RegistryInit::Add(const char * libName,TfRegistryManager::RegistrationFunctionType func,const char * typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-762922"></a>

## Tf_RegistryInit::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/registryManager.h, строка 129 · function

```
void Tf_RegistryInit::Add(const char * libName,void (* func)(T *,U *),const char * typeName)
```

AST · строки 129–134

```
133 Вызывает Add(libName,(TfRegistryManager::RegistrationFunctionType)func,typeName)
```

<a id="sym-762923"></a>

## TfSafeOutputFile::TfSafeOutputFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 34 · prototype

```
TfSafeOutputFile::TfSafeOutputFile(TfSafeOutputFile const &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762924"></a>

## TfSafeOutputFile::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 35 · prototype

```
TfSafeOutputFile & TfSafeOutputFile::operator =(TfSafeOutputFile const &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762925"></a>

## TfSafeOutputFile::TfSafeOutputFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 37 · prototype

```
TfSafeOutputFile::TfSafeOutputFile()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-762926"></a>

## TfSafeOutputFile::TfSafeOutputFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 39 · function

```
TfSafeOutputFile::TfSafeOutputFile(TfSafeOutputFile && other)
```

AST · строки 39–43

```
40 Инициализирует — : _file(other._file) , _targetFileName(std::move(other._targetFileName)) , _tempFileName(std::move(other._tempFileName))
43 Записывает в other._file значение nullptr
```

<a id="sym-762927"></a>

## TfSafeOutputFile::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 45 · function

```
TfSafeOutputFile & TfSafeOutputFile::operator =(TfSafeOutputFile && other)
```

Границы Ctags · строки 45–51

```
46 Записывает в _file значение other._file
47 Записывает в _targetFileName значение std::move(other._targetFileName)
48 Записывает в _tempFileName значение std::move(other._tempFileName)
49 Записывает в other._file значение nullptr
50 Возвращает *this
```

<a id="sym-762928"></a>

## TfSafeOutputFile::~TfSafeOutputFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 54 · prototype

```
TF_API TfSafeOutputFile::~TfSafeOutputFile()
```

Комментарий исходника

```
Destructor invokes Close().
```

<a id="sym-762929"></a>

## TfSafeOutputFile::Update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 57 · prototype

```
TF_API TfSafeOutputFile TfSafeOutputFile::Update(std::string const & fileName)
```

Комментарий исходника

```
Open \p fileName for update ("r+").
```

<a id="sym-762930"></a>

## TfSafeOutputFile::Replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 62 · prototype

```
TF_API TfSafeOutputFile TfSafeOutputFile::Replace(std::string const & fileName)
```

Комментарий исходника

```
Arrange for \p fileName to be replaced.  Create a sibling temporary file
and open that for writing.  When Close() is called (or the destructor is
run) close the temporary file and rename it over \p fileName.
```

<a id="sym-762931"></a>

## TfSafeOutputFile::Close

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 66 · prototype

```
TF_API void TfSafeOutputFile::Close()
```

Комментарий исходника

```
Close the file.  If the file was opened with Replace(), rename the
temporary file over the target file to replace it.
```

<a id="sym-762932"></a>

## TfSafeOutputFile::Discard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 71 · prototype

```
TF_API void TfSafeOutputFile::Discard()
```

Комментарий исходника

```
Close the file.  If the file was opened with Replace(), the temporary
file is removed and not renamed over the target file.  It is an error
to call this for files opened for Update.
```

<a id="sym-762933"></a>

## TfSafeOutputFile::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 74 · function

```
FILE * TfSafeOutputFile::Get() const
```

AST · строки 74–74

```
74 Возвращает _file
```

<a id="sym-762934"></a>

## TfSafeOutputFile::ReleaseUpdatedFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 79 · prototype

```
TF_API FILE * TfSafeOutputFile::ReleaseUpdatedFile()
```

Комментарий исходника

```
If the underlying file was opened by Update(), return it.  The caller
takes responsibility for closing the file later.  It is an error to call
this for files opened for Replace.
```

<a id="sym-762935"></a>

## TfSafeOutputFile::IsOpenForUpdate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeOutputFile.h, строка 83 · prototype

```
TF_API bool TfSafeOutputFile::IsOpenForUpdate() const
```

Комментарий исходника

```
Return true if this TfSafeOutputFile was created by a call to Update(),
false otherwise.
```

<a id="sym-762936"></a>

## TfSafeTypeCompare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeTypeCompare.h, строка 24 · function

```
PXR_NAMESPACE_OPEN_SCOPE bool TfSafeTypeCompare(const std::type_info & t1,const std::type_info & t2)
```

AST · строки 24–47

```
26 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC
27   Возвращает t1 == t2
28   Ветка препроцессора — #else
45     Возвращает std::strcmp(t1.name(), t2.name()) == 0
```

<a id="sym-762937"></a>

## TfSafeDynamic_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/safeTypeCompare.h, строка 60 · function

```
TO TfSafeDynamic_cast(FROM * ptr)
```

AST · строки 60–62

```
61 Возвращает dynamic_cast<TO>(ptr)
```

<a id="sym-762938"></a>

## TfScopeDescription::TfScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 51 · prototype

```
TfScopeDescription::TfScopeDescription()
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762939"></a>

## TfScopeDescription::TfScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 52 · prototype

```
TfScopeDescription::TfScopeDescription(TfScopeDescription const &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762940"></a>

## TfScopeDescription::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 53 · prototype

```
TfScopeDescription & TfScopeDescription::operator =(TfScopeDescription const &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762941"></a>

## TfScopeDescription::TfScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 59 · prototype

```
TF_API TfScopeDescription::TfScopeDescription(std::string const & description,TfCallContext const & context=TfCallContext ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762942"></a>

## TfScopeDescription::TfScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 66 · prototype

```
TF_API TfScopeDescription::TfScopeDescription(std::string && description,TfCallContext const & context=TfCallContext ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762943"></a>

## TfScopeDescription::TfScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 73 · prototype

```
TF_API TfScopeDescription::TfScopeDescription(char const * description,TfCallContext const & context=TfCallContext ())
```

Реализация для этой записи пока не установлена.

<a id="sym-762944"></a>

## TfScopeDescription::~TfScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 78 · prototype

```
TF_API TfScopeDescription::~TfScopeDescription()
```

Комментарий исходника

```
Destructor.
Pop the description stack in this thread.
```

<a id="sym-762945"></a>

## TfScopeDescription::SetDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 83 · prototype

```
TF_API void TfScopeDescription::SetDescription(std::string const & description)
```

Комментарий исходника

```
Replace the description stack entry for this scope description.  Caller
guarantees that the string \p description lives at least as long as this
TfScopeDescription object.
```

<a id="sym-762946"></a>

## TfScopeDescription::SetDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 87 · prototype

```
TF_API void TfScopeDescription::SetDescription(std::string && description)
```

Комментарий исходника

```
Replace the description stack entry for this scope description.  This
object adopts ownership of the rvalue \p description.
```

<a id="sym-762947"></a>

## TfScopeDescription::SetDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 92 · prototype

```
TF_API void TfScopeDescription::SetDescription(char const * description)
```

Комментарий исходника

```
Replace the description stack entry for this scope description.  Caller
guarantees that the string \p description lives at least as long as this
TfScopeDescription object.
```

<a id="sym-762948"></a>

## Tf_GetPreviousScopeDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 96 · function

```
TfScopeDescription * Tf_GetPreviousScopeDescription(TfScopeDescription * d)
```

AST · строки 96–98

```
97 Возвращает d->_prev
```

<a id="sym-762949"></a>

## Tf_GetScopeDescriptionText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 100 · function

```
char const * Tf_GetScopeDescriptionText(TfScopeDescription * d)
```

AST · строки 100–102

```
101 Возвращает d->_description
```

<a id="sym-762950"></a>

## Tf_GetScopeDescriptionContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 104 · function

```
TfCallContext const & Tf_GetScopeDescriptionContext(TfScopeDescription * d)
```

AST · строки 104–106

```
105 Возвращает d->_context
```

<a id="sym-762951"></a>

## TfScopeDescription::_Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 108 · prototype

```
void TfScopeDescription::_Push()
```

Реализация для этой записи пока не установлена.

<a id="sym-762952"></a>

## TfScopeDescription::_Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 109 · prototype

```
void TfScopeDescription::_Pop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-762953"></a>

## TfGetCurrentScopeDescriptionStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 123 · prototype

```
TF_API std::vector<std::string> TfGetCurrentScopeDescriptionStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-762954"></a>

## TfGetThisThreadScopeDescriptionStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 129 · prototype

```
TF_API std::vector<std::string> TfGetThisThreadScopeDescriptionStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-762955"></a>

## Tf_DescribeScopeFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 142 · function

```
std::string Tf_DescribeScopeFormat(const char * fmt,Args &&...args)
```

AST · строки 142–144

```
143 Возвращает TfStringPrintf(fmt, std::forward<Args>(args)...)
```

<a id="sym-762956"></a>

## Tf_DescribeScopeFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 150 · function

```
const char * Tf_DescribeScopeFormat(const char * fmt)
```

AST · строки 150–150

```
150 Возвращает fmt
```

<a id="sym-762957"></a>

## Tf_DescribeScopeFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 153 · function

```
std::string && Tf_DescribeScopeFormat(std::string && fmt)
```

Возвращает результат std::move с аргументами fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает std::move(fmt)
```

<a id="sym-762958"></a>

## Tf_DescribeScopeFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scopeDescription.h, строка 156 · function

```
const std::string & Tf_DescribeScopeFormat(const std::string & fmt)
```

AST · строки 156–156

```
156 Возвращает fmt
```

<a id="sym-762959"></a>

## TfScoped::TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 35 · prototype

```
TfScoped::TfScoped(TfScoped const &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762960"></a>

## TfScoped::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 36 · prototype

```
TfScoped & TfScoped::operator =(TfScoped const &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762961"></a>

## TfScoped::TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 42 · function

```
TfScoped::TfScoped(const Procedure & leave)
```

AST · строки 42–42

```
42 Инициализирует — : _onExit(leave)
42 Пустое тело функции.
```

<a id="sym-762962"></a>

## TfScoped::~TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 44 · function

```
TfScoped::~TfScoped()
```

Передаёт управление _onExit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает _onExit()
```

<a id="sym-762963"></a>

## TfScoped::operator new

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 48 · prototype

```
void * TfScoped::operator new(::std::size_t size)
```

Комментарий исходника

```
Can't put these on the heap.  No implementation needed.
```

<a id="sym-762964"></a>

## TfScoped::TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 57 · prototype

```
TfScoped::TfScoped(TfScoped const &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762965"></a>

## TfScoped::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 58 · prototype

```
TfScoped & TfScoped::operator =(TfScoped const &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762966"></a>

## TfScoped::TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 64 · function

```
TfScoped::TfScoped(T * obj,const Procedure & leave)
```

AST · строки 64–65

```
64 Инициализирует — : _obj(obj), _onExit(leave)
65 Пустое тело функции.
```

<a id="sym-762967"></a>

## TfScoped::~TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 67 · function

```
TfScoped::~TfScoped()
```

AST с фрагментами · строки 67–67

```
67 Вызывает (_obj->*_onExit)()
```

<a id="sym-762968"></a>

## TfScoped::operator new

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 71 · prototype

```
void * TfScoped::operator new(::std::size_t size)
```

Комментарий исходника

```
Can't put these on the heap.  No implementation needed.
```

<a id="sym-762969"></a>

## TfScoped::TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 81 · prototype

```
TfScoped::TfScoped(TfScoped const &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762970"></a>

## TfScoped::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 82 · prototype

```
TfScoped & TfScoped::operator =(TfScoped const &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762971"></a>

## TfScoped::TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 88 · function

```
TfScoped::TfScoped(const Procedure & leave,T * obj)
```

AST · строки 88–89

```
88 Инициализирует — : _obj(obj), _onExit(leave)
89 Пустое тело функции.
```

<a id="sym-762972"></a>

## TfScoped::~TfScoped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 91 · function

```
TfScoped::~TfScoped()
```

Передаёт управление _onExit с аргументами _obj. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает _onExit(_obj)
```

<a id="sym-762973"></a>

## TfScoped::operator new

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 95 · prototype

```
void * TfScoped::operator new(::std::size_t size)
```

Комментарий исходника

```
Can't put these on the heap.  No implementation needed.
```

<a id="sym-762974"></a>

## TfScopedVar::TfScopedVar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 117 · prototype

```
TfScopedVar::TfScopedVar(TfScopedVar const &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762975"></a>

## TfScopedVar::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 118 · prototype

```
TfScopedVar & TfScopedVar::operator =(TfScopedVar const &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762976"></a>

## TfScopedVar::TfScopedVar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 124 · function

```
TfScopedVar::TfScopedVar(T & x,const T & val)
```

AST · строки 124–129

```
124 Инициализирует — : _x(&x), _old(x)
128 Записывает в x значение val
```

<a id="sym-762977"></a>

## TfScopedVar::~TfScopedVar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 131 · function

```
TfScopedVar::~TfScopedVar()
```

AST · строки 131–131

```
131 Записывает в *_x значение _old
```

<a id="sym-762978"></a>

## TfScopedVar::operator new

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 135 · prototype

```
void * TfScopedVar::operator new(::std::size_t size)
```

Комментарий исходника

```
Can't put these on the heap.  No implementation needed.
```

<a id="sym-762979"></a>

## TfScopedAutoVar::TfScopedAutoVar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 164 · prototype

```
TfScopedAutoVar::TfScopedAutoVar(TfScopedAutoVar const &)
```

Явное объявление · строки 164–164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-762980"></a>

## TfScopedAutoVar::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 165 · prototype

```
TfScopedAutoVar & TfScopedAutoVar::operator =(TfScopedAutoVar const &)
```

Явное объявление · строки 165–165

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-762981"></a>

## TfScopedAutoVar::TfScopedAutoVar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 172 · function

```
TfScopedAutoVar::TfScopedAutoVar(T & x,const T & val)
```

AST · строки 172–176

```
172 Инициализирует — : _scope(std::bind(&TfScopedAutoVar::_Set<T>, &x, x))
175 Записывает в x значение val
```

<a id="sym-762982"></a>

## TfScopedAutoVar::_Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 181 · function

```
void TfScopedAutoVar::_Set(T * x,const T & val)
```

AST · строки 181–184

```
183 Записывает в *x значение val
```

<a id="sym-762983"></a>

## TfScopedAutoVar::operator new

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scoped.h, строка 187 · prototype

```
void * TfScopedAutoVar::operator new(::std::size_t size)
```

Комментарий исходника

```
Can't put these on the heap.  No implementation needed.
```

<a id="sym-762984"></a>

## TfScriptModuleLoader::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 48 · function

```
TF_API This & TfScriptModuleLoader::GetInstance()
```

Границы Ctags · строки 48–50

```
49 Возвращает TfSingleton<This>::GetInstance()
```

<a id="sym-762985"></a>

## TfScriptModuleLoader::RegisterLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 57 · prototype

```
TF_API void TfScriptModuleLoader::RegisterLibrary(TfToken const & name,TfToken const & moduleName,std::vector<TfToken> const & predecessors)
```

Реализация для этой записи пока не установлена.

<a id="sym-762986"></a>

## TfScriptModuleLoader::LoadModules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 64 · prototype

```
TF_API void TfScriptModuleLoader::LoadModules()
```

Реализация для этой записи пока не установлена.

<a id="sym-762987"></a>

## TfScriptModuleLoader::LoadModulesForLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 69 · prototype

```
TF_API void TfScriptModuleLoader::LoadModulesForLibrary(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-762988"></a>

## TfScriptModuleLoader::GetModulesDict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 74 · prototype

```
TF_API pxr_boost::python::dict TfScriptModuleLoader::GetModulesDict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-762989"></a>

## TfScriptModuleLoader::WriteDotFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 79 · prototype

```
TF_API void TfScriptModuleLoader::WriteDotFile(std::string const & file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762990"></a>

## TfScriptModuleLoader::_LibInfo::_LibInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 85 · prototype

```
TfScriptModuleLoader::_LibInfo::_LibInfo()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-762991"></a>

## TfScriptModuleLoader::_LibInfo::_LibInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 86 · function

```
TfScriptModuleLoader::_LibInfo::_LibInfo(TfToken const & moduleName,std::vector<TfToken> && predecessors)
```

AST · строки 86–89

```
88 Инициализирует — : moduleName(moduleName) , predecessors(predecessors)
89 Пустое тело функции.
```

<a id="sym-762992"></a>

## TfScriptModuleLoader::TfScriptModuleLoader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 101 · prototype

```
TfScriptModuleLoader::TfScriptModuleLoader()
```

Вхождение вызова · строки 101–101

```
101 В теле другой функции вызывается TfScriptModuleLoader(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-762993"></a>

## TfScriptModuleLoader::~TfScriptModuleLoader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 102 · prototype

```
TfScriptModuleLoader::~TfScriptModuleLoader()
```

Реализация для этой записи пока не установлена.

<a id="sym-762994"></a>

## TfScriptModuleLoader::_FindInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 104 · prototype

```
_LibInfo const * TfScriptModuleLoader::_FindInfo(TfToken const & lib) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762995"></a>

## TfScriptModuleLoader::_LoadLibModules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 106 · prototype

```
void TfScriptModuleLoader::_LoadLibModules(std::vector<_LibAndInfo const * > const & toLoad) const
```

Реализация для этой записи пока не установлена.

<a id="sym-762996"></a>

## TF_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/scriptModuleLoader.h, строка 112 · prototype

```
TF_API_TEMPLATE_CLASS(TfSingleton<TfScriptModuleLoader>)
```

[Одноимённые определения макроса](macros.md#macro-1861)

<a id="sym-762997"></a>

## TfSetenv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/setenv.h, строка 34 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API bool TfSetenv(const std::string & envName,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-762998"></a>

## TfUnsetenv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/setenv.h, строка 49 · prototype

```
TF_API bool TfUnsetenv(const std::string & envName)
```

Реализация для этой записи пока не установлена.

<a id="sym-762999"></a>

## TfSingleton::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/singleton.h, строка 120 · function

```
T & TfSingleton::GetInstance()
```

Границы Ctags с фрагментами · строки 120–132

```
124 Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_UNDEFINED_VAR_TEMPLATE T *p = _instance.load();
127 Если (!p)
128   Записывает в p значение _CreateInstance(_instance)
130 Объявляет — ARCH_PRAGMA_POP return *p;
```

<a id="sym-763000"></a>

## TfSingleton::CurrentlyExists

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/singleton.h, строка 138 · function

```
bool TfSingleton::CurrentlyExists()
```

AST с фрагментами · строки 138–146

```
142 Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_UNDEFINED_VAR_TEMPLATE return static_cast<bool>(_instance.load());
145 Операция — ARCH_PRAGMA_POP
```

