# Kotost First Person 0.3.0

Look down to see your skin, legs, arms and held items. While you glide with elytra the torso and wings disappear from your view and Horizon draws its own hands. Your body returns when you land. Creative flight keeps the upright model.

## Install

Download [kotost_firstperson-0.3.0.hmod](https://github.com/Leks2000/kotost-firstperson/releases/download/v0.3.0/kotost_firstperson-0.3.0.hmod) and place it in the profile's `horizon-mods/` folder. Choose a compatible Horizon build and review the native mod prompt. This is client-side Rust code, compiled by the launcher and run with your user permissions. No other mod is required.

Built for Horizon 26.4.1 (a397cae). The compatibility checker also reports a fit for 26.3 (c666da0). Use only one first-person body renderer. Remove older copies from the profile before upgrading. Skip this package in custom clients that already include the effect.

## Settings

- **Show items in the model's hands** uses the animated arms and both held items. Turn it off to keep the separate hand view with the body.
- **Use game hands during item use** switches to Horizon's hands while eating, drinking, aiming or using another item. Both switches default to on.

Swimming, spin attacks and gliding leave the view to the game. This release does not bundle hand animation mods. Older text settings are not imported.

## Установка

Положите один файл `kotost_firstperson-0.3.0.hmod` в папку `horizon-mods/` профиля Horizon. Уберите предыдущую версию и другие моды, рисующие тело от первого лица. Если эффект уже встроен в клиент, второй экземпляр не нужен.

Во время полёта на элитрах игра показывает руки без тела и крыльев перед камерой. В творческом полёте тело остаётся видимым. В настройках мода можно выбрать руки модели или обычные руки игры и отдельно настроить их показ при использовании предметов.

## Development

The [SDK source](sdk/) uses the public first-person body and hand hooks. Run `cargo horizon-mod build` from that directory with the matching SDK. See the [build and test results](docs/build-0.3.0.txt). The root mixin files and gallery belong to the [legacy 0.1.1 release](https://github.com/Leks2000/kotost-firstperson/tree/v0.1.1).

MIT © 2026 Kotost Games. No Minecraft assets or third-party mods are included in the package. Independent of Mojang, Microsoft and the Horizon project.
