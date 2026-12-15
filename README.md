# Loudroom (starter)

## Put it on GitHub
1. Make a new empty repository on github.com (no README, no .gitignore).
2. In this folder run:
   ```
   git init
   git add .
   git commit -m "First commit"
   git branch -M main
   git remote add origin https://github.com/YOUR_NAME/loudroom.git
   git push -u origin main
   ```
3. Never commit your bot token. `.env` and key files are already ignored.

## Get an installable app (APK) from GitHub
1. After you push, open the repository -> **Actions** tab -> **Build Android app**.
2. Wait for it to finish (it can take 10-20 minutes the first time).
3. Open the finished run, scroll to **Artifacts**, download **loudroom-android**.
4. Unzip it and send the `.apk` to your phone.
5. On the phone, open the `.apk` and allow "Install unknown apps" if asked.

You can also start a build by hand: Actions -> Build Android app -> **Run workflow**.

## Run on Android (for development)
1. Install Rust and Android Studio (SDK + NDK); set ANDROID_HOME and ANDROID_NDK_HOME.
2. `rustup target add aarch64-linux-android`
3. `cargo install dioxus-cli`
4. In this folder: `dx serve --platform android` (on a Mac, `--platform ios` for iPhone)

## Chat setup
Create a bot at discord.com/developers/applications, turn on Message Content Intent,
invite it with View Channel, Read Message History and Send Messages,
then paste its token and a channel ID into the app. Keep the token private.

## Not included yet
Voice calls, live mic/speaker hookup for the volume plugin, saving settings.
