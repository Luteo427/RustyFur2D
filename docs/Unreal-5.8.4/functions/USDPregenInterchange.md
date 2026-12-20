# USDPregenInterchange

[Все модули](README.md)

## `` USDPregenBlueprintLibrary:ImportFile ``

Запускает асинхронный импорт USD Pregen, описанный ImportOptions. Если
привязано, OnImportDone срабатывает в игровом потоке после того, как манифесты были
сохранены, при необходимости записаны, и (если ImportOptions.bAutoSavePackages равно
true) пакеты импортированных ресурсов были сохранены на диск.

Это обёртка для FUSDPregenInterchangeModule::ImportFile, предназначенная для Python и Blueprint.
OnImportDone является необязательным.

=== Использование Python ===
  import unreal

  import_options = unreal.PregenImportOptions()
  import_options.source_file_path = \'/abs/path/to/scene.usda\'

  # Выбор плагина и параметры обнаружения/хранилища находятся
 # во вложенных структурах параметров. Оставьте любое поле пустым, чтобы использовать значение по умолчанию.
  import_options.discovery_options.discovery_plugin_name = \'my_studio_discovery\'
  import_options.discovery_options.definition_prefix = \'Shot_42_\'
  import_options.discovery_options.initial_path = \'/Root/Hero\'
  import_options.storage_options.storage_plugin_name = \'json_storage\'
  import_options.storage_options.package_sub_path_template = \'assets/${DEFINITION_NAME}/${PERMUTATION_ID}\'

  # Without callback (fire-and-forget):
  unreal.USDPregenBlueprintLibrary.import_file(import_options, unreal.USDPregenOnImportDoneDynamic())

  # With callback:
  def on_done(completed_options, success, saved_paths):
      print(\'Done!\')

  delegate = unreal.USDPregenOnImportDoneDynamic()
  delegate.bind_callable(on_done)
  unreal.USDPregenBlueprintLibrary.import_file(import_options, delegate)

`` /Script/USDPregenInterchange.USDPregenBlueprintLibrary:ImportFile ``

