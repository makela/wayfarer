use crate::assets;
use maud::{Markup, html};

// Chinese text is marked as such, so screen readers pronounce it as Chinese
// and browsers pick Chinese forms of the characters.
fn name_table(names: &[(&str, &str, &str, &str)]) -> Markup {
    html! {
        @for (i, (_, characters, pinyin, name)) in names.iter().enumerate() {
            div .index { (format!("{}.", i+1)) }
            div .characters lang="zh" { (characters) }
            div .pinyin lang="zh-Latn-pinyin" { (pinyin) }
            div .english { (name) }
        }
    }
}

#[expect(clippy::too_many_lines)]
#[must_use]
pub fn get_slow_set_names() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        ("00:00", "预备式", "Yùbèi shì", "Preparation"),
        (
            "00:04",
            "太极起式",
            "Tàijí qǐ shì",
            "Tai Chi Starting Movement",
        ),
        ("00:12", "揽雀尾", "Lǎn què wěi", "Embrace the Bird's Tail"),
        ("00:47", "单鞭", "Dān biān", "Single Whip"),
        ("01:05", "提手", "Tí shǒu", "Close Hands"),
        (
            "01:11",
            "白鹤亮翅",
            "Báihè liàng chì",
            "White Crane Spreads Wings",
        ),
        (
            "01:26",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        ("01:41", "手挥琵琶", "Shǒu huī pípá", "Play the Guitar"),
        (
            "01:49",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        (
            "01:59",
            "右搂膝拗步",
            "Yòu lǒu xī níu bù",
            "Brush Right Knee and Push",
        ),
        (
            "02:10",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        ("02:19", "手挥琵琶", "Shǒu huī pípá", "Play the Guitar"),
        (
            "02:27",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        (
            "02:37",
            "进步搬揽捶",
            "Jìn bù bān lǎn chuí",
            "Step Forward and Punch",
        ),
        ("02:56", "如封似闭", "Rú fēng sì bì", "Retreat and Seal"),
        ("03:12", "十字手", "Shí zì shǒu", "Cross Hands"),
        (
            "03:26",
            "抱虎归山",
            "Bào hǔ guī shān",
            "Carry Tiger Back to Mountain",
        ),
        ("04:09", "肘底看捶", "Zhǒu dǐ kàn chuí", "Fist Under Elbow"),
        (
            "04:42",
            "倒撵猴",
            "Dào niǎn hóu",
            "Step Back and Repulse Monkey",
        ),
        ("05:14", "斜飞式", "Xié fēi shì", "Slanted Flying"),
        ("05:30", "提手", "Tí shǒu", "Close Hands"),
        (
            "05:39",
            "白鹤亮翅",
            "Báihè liàng chì",
            "White Crane Spreads Wings",
        ),
        (
            "05:55",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        (
            "06:12",
            "海底针",
            "Hǎi dǐ zhēn",
            "Needle at the Bottom of the Sea",
        ),
        ("06:25", "山通背", "Shān tōng bì", "Raise Arms and Push"),
        ("06:37", "撇身捶", "Piē shēn chuí", "Fist Near the Waist"),
        (
            "06:56",
            "上步搬揽捶",
            "Shàng bù bān lǎn chuí",
            "Step Forward and Punch",
        ),
        ("07:23", "揽雀尾", "Lǎn què wěi", "Embrace the Bird's Tail"),
        ("08:07", "单鞭", "Dān biān", "Single Whip"),
        ("08:29", "云手", "Yún shǒu", "Cloud Hands"),
        ("09:20", "单鞭", "Dān biān", "Single Whip"),
        ("09:32", "高探马", "Gāo tàn mǎ", "High-Pat the Horse"),
        ("09:40", "右分脚", "Yòu fēn jiǎo", "Right Side Kick"),
        ("09:59", "左分脚", "Zuǒ fèn jiǎo", "Left Side Kick"),
        (
            "10:17",
            "转身蹬脚",
            "Zhuǎn shēn dēng jiǎo",
            "Turn Back and Heel Kick",
        ),
        (
            "10:38",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        (
            "10:47",
            "右搂膝拗步",
            "Yòu lǒu xī níu bù",
            "Brush Right Knee and Push",
        ),
        (
            "10:57",
            "进步栽捶",
            "Jìn bù zāi chuí",
            "Step Forward and Punch Down",
        ),
        ("11:08", "撇身捶", "Piē shēn chuí", "Fist Near the Waist"),
        (
            "11:28",
            "上步搬揽捶",
            "Shàng bù bān lǎn chuí",
            "Step Forward and Punch",
        ),
        (
            "11:55",
            "斜身右蹬脚",
            "Xié shēn yòu dēng jiǎo",
            "Twist Body and Right Heel Kick",
        ),
        ("12:11", "打虎式", "Dǎ hǔ shì", "Strike the Tiger"),
        (
            "12:45",
            "回身右蹬脚",
            "Huí shēn yòu dēng jiǎo",
            "Sit Back and Right Heel Kick",
        ),
        (
            "13:00",
            "双凤贯耳",
            "Shuāng fèng guàn ěr",
            "Double Winds Through the Ears",
        ),
        ("13:21", "左蹬脚", "Zuǒ dēng jiǎo", "Left Heel Kick"),
        (
            "13:34",
            "转身右蹬脚",
            "Zhuǎn shēn yòu dēng jiǎo",
            "Turn Around and Right Heel Kick",
        ),
        (
            "13:51",
            "上步搬揽捶",
            "Shàng bù bān lǎn chuí",
            "Step Forward and Punch",
        ),
        ("14:06", "如封似闭", "Rú fēng sì bì", "Retreat and Seal"),
        ("14:21", "十字手", "Shí zì shǒu", "Cross Hands"),
        (
            "14:35",
            "抱虎归山",
            "Bào hǔ guī shān",
            "Carry Tiger Back to Mountain",
        ),
        ("15:18", "斜单鞭", "Xié dān biān", "Diagonal Single Whip"),
        (
            "15:40",
            "野马分鬃",
            "Yěmǎ fēn zōng",
            "Part the Wild Horse's Mane",
        ),
        ("16:15", "揽雀尾", "Lǎn què wěi", "Embrace the Bird's Tail"),
        ("17:00", "单鞭", "Dān biān", "Single Whip"),
        (
            "17:22",
            "玉女穿梭",
            "Yùnǚ chuān suō",
            "Fair Lady Works the Shuttle",
        ),
        ("18:31", "揽雀尾", "Lǎn què wěi", "Embrace the Bird's Tail"),
        ("19:19", "单鞭", "Dān biān", "Single Whip"),
        ("19:42", "云手", "Yún shǒu", "Cloud Hands"),
        ("20:35", "单鞭", "Dān biān", "Single Whip"),
        (
            "20:47",
            "单鞭下式",
            "Dān biān xià shì",
            "Single Whip Lower Posture",
        ),
        (
            "20:54",
            "金鸡独立",
            "Jīnjī dú lì",
            "Golden Rooster Stands on One Leg",
        ),
        (
            "21:11",
            "倒撵猴",
            "Dào niǎn hóu",
            "Step Back and Repulse Monkey",
        ),
        ("21:46", "斜飞式", "Xié fēi shì", "Slanted Flying"),
        ("22:04", "提手", "Tí shǒu", "Close Hands"),
        (
            "22:13",
            "白鹤亮翅",
            "Báihè liàng chì",
            "White Crane Spreads Wings",
        ),
        (
            "22:31",
            "左搂膝拗步",
            "Zuǒ lǒu xī níu bù",
            "Brush Left Knee and Push",
        ),
        (
            "22:47",
            "海底针",
            "Hǎi dǐ zhēn",
            "Needle at the Bottom of the Sea",
        ),
        ("23:00", "山通背", "Shān tōng bì", "Raise Arms and Push"),
        (
            "23:12",
            "白蛇吐信",
            "Báishé tǔ xìn",
            "White Snake Flicks Tongue",
        ),
        (
            "23:36",
            "上步搬揽捶",
            "Shàng bù bān lǎn chuí",
            "Step Forward and Punch",
        ),
        ("23:58", "揽雀尾", "Lǎn què wěi", "Embrace the Bird's Tail"),
        ("24:39", "单鞭", "Dān biān", "Single Whip"),
        ("25:03", "云手", "Yún shǒu", "Cloud Hands"),
        ("25:54", "单鞭", "Dān biān", "Single Whip"),
        ("26:06", "高探马", "Gāo tàn mǎ", "High-Pat the Horse"),
        ("26:14", "代穿掌", "Dài chuān zhǎng", "Thrust Out Palm"),
        (
            "26:21",
            "转身十字腿",
            "Zhuǎn shēn shízì tuǐ",
            "Turn Around and Cross-Kick",
        ),
        (
            "26:33",
            "进步指裆捶",
            "Jìnbù zhǐ dāng chuí",
            "Step Forward and Punch Groin",
        ),
        (
            "26:47",
            "上步揽雀尾",
            "Shàng bù lǎn què wěi",
            "Embrace the Bird's Tail with Step",
        ),
        ("27:30", "单鞭", "Dān biān", "Single Whip"),
        (
            "27:53",
            "单鞭下式",
            "Dān biān xià shì",
            "Single Whip Lower Posture",
        ),
        (
            "28:01",
            "上步七星捶",
            "Shàng bù qīxīng chuí",
            "Step Forward and Cross-Punch",
        ),
        (
            "28:10",
            "退步跨虎",
            "Tuì bù kuà hǔ",
            "Step Back Over the Tiger",
        ),
        (
            "28:22",
            "转身双摆莲",
            "Zhuǎn shēn shuāng bǎi lián",
            "Turn Around and Slap-Kick",
        ),
        (
            "28:39",
            "弯弓射虎",
            "Wān gōng shè hǔ",
            "Draw Bow and Shoot Tiger",
        ),
        (
            "28:50",
            "上步搬揽捶",
            "Shàng bù bān lǎn chuí",
            "Step Forward and Punch",
        ),
        ("29:14", "如封似闭", "Rú fēng sì bì", "Retreat and Seal"),
        ("29:28", "十字手", "Shí zì shǒu", "Cross Hands"),
        ("29:43", "合太极", "Hé Tàijí", "Tai Chi Ending Movement"),
    ]
}

#[expect(clippy::too_many_lines)]
#[must_use]
pub fn get_sword_names() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        ("", "太极起式", "Tàijí qǐ shì", "Tai Chi Starting Movement"),
        (
            "",
            "三環套月",
            "Sān huán tào yuè",
            "Three Rings Around the Moon",
        ),
        ("", "魁星式", "Kuí xīng shì", "The Big Dipper"),
        (
            "",
            "燕子抄水",
            "Yàn zǐ chāo shuǐ",
            "Swallow Touching the Water",
        ),
        (
            "",
            "左右攔掃",
            "Zuǒ yòu lán sǎo",
            "Side Sweeping, Left and Right",
        ),
        ("", "小魁星", "Xiǎo kuí xīng", "The Little Dipper"),
        (
            "",
            "燕子歸巢",
            "Yàn zǐ guī cháo",
            "Swallow Returning to the Nest",
        ),
        ("", "靈貓捕鼠", "Líng māo bǔ shǔ", "Cat Chasing the Mouse"),
        (
            "",
            "鳳凰抬頭",
            "Fèng huáng tái tóu",
            "Phoenix Raising Her Head",
        ),
        (
            "",
            "黃蜂入洞",
            "Huáng fēng rù dòng",
            "Wasp Flying into the Cave",
        ),
        (
            "",
            "鳳凰右展翅",
            "Fèng huáng yòu zhǎn chì",
            "Phoenix Spreading Her Right Wing",
        ),
        ("", "小魁星", "Xiǎo kuí xīng", "The Little Dipper"),
        (
            "",
            "鳳凰左展翅",
            "Fèng huáng zuǒ zhǎn chì",
            "Phoenix Spreading Her Left Wing",
        ),
        ("", "等魚式", "Děng yú shì", "Fishing Posture"),
        (
            "",
            "左右龍行",
            "Zuǒ yòu lóng xíng",
            "Dragon Walking, Left and Right",
        ),
        (
            "",
            "宿鳥投林",
            "Sù niǎo tóu lín",
            "Birds Returning to the Trees",
        ),
        (
            "",
            "烏龍擺尾",
            "Wū lóng bǎi wěi",
            "Dark Dragon Waving His Tail",
        ),
        (
            "",
            "青龍出海",
            "Qīng lóng chū hǎi",
            "Dragon Coming Out of the Sea",
        ),
        (
            "",
            "風捲荷葉",
            "Fēng juǎn hé yè",
            "Wind Sweeping Lotus Leaves",
        ),
        (
            "",
            "左右獅子搖頭",
            "Zuǒ yòu shīzǐ yáo tóu",
            "Lion Shaking His Head, Left and Right",
        ),
        ("", "虎抱頭", "Hǔ bào tóu", "Holding the Tiger's Head"),
        (
            "",
            "野馬跳澗",
            "Yě mǎ tiào jiàn",
            "Wild Horse Leaping Over the Creek",
        ),
        ("", "勒馬式", "Lè mǎ shì", "Reining the Horse"),
        ("", "指南針", "Zhǐ nán zhēn", "The Compass"),
        (
            "",
            "左右迎風撣塵",
            "Zuǒ yòu yíng fēng dǎn chén",
            "Dusting Against the Wind, Left and Right",
        ),
        (
            "",
            "順水推舟",
            "Shùn shuǐ tuī zhōu",
            "Current Pushing the Boat",
        ),
        (
            "",
            "流星趕月",
            "Liú xīng gǎn yuè",
            "Meteor Chasing the Moon",
        ),
        (
            "",
            "天馬行空",
            "Tiān mǎ xíng kōng",
            "Fairy Horse Galloping in the Sky",
        ),
        ("", "挑簾式", "Tiāo lián shì", "Lifting the Curtain"),
        (
            "",
            "左右車輪",
            "Zuǒ yòu chē lún",
            "Wagon Wheeling, Left and Right",
        ),
        ("", "燕子銜泥", "Yàn zǐ xián ní", "Swallow Carrying Dirt"),
        (
            "",
            "大鵬展翅",
            "Dà péng zhǎn chì",
            "Eagle Spreading His Wings",
        ),
        (
            "",
            "海底撈月",
            "Hǎi dǐ lāo yuè",
            "Scooping the Moon from the Sea",
        ),
        ("", "懷中抱月", "Huái zhōng bào yuè", "Embracing the Moon"),
        (
            "",
            "哪吒探海",
            "Nǎ Zhā tàn hǎi",
            "Na Zha Venturing into the Sea",
        ),
        (
            "",
            "犀牛望月",
            "Xī niú wàng yuè",
            "Rhinoceros Gazing at the Moon",
        ),
        ("", "射雁式", "Shè yàn shì", "Shooting the Wild Goose"),
        (
            "",
            "青龍探爪",
            "Qīng lóng tàn zhǎo",
            "Dragon Stretching Her Claw",
        ),
        (
            "",
            "鳳凰雙展翅",
            "Fèng huáng shuāng zhǎn chì",
            "Phoenix Spreading Her Wings",
        ),
        (
            "",
            "左右跨攔",
            "Zuǒ yòu kuà lán",
            "Crossing the Fence, Left and Right",
        ),
        ("", "射雁式", "Shè yàn shì", "Shooting the Wild Goose"),
        (
            "",
            "白猿獻果",
            "Bái yuán xiàn guǒ",
            "White Ape Offering Fruits",
        ),
        (
            "",
            "左右落花",
            "Zuǒ yòu luò huā",
            "Falling Flowers, Left and Right",
        ),
        (
            "",
            "玉女穿梭",
            "Yùnǚ chuān suō",
            "Fair Lady Works the Shuttle",
        ),
        (
            "",
            "白虎攪尾",
            "Bái hǔ jiǎo wěi",
            "White Tiger Raising His Tail",
        ),
        (
            "",
            "魚躍龍門",
            "Yú yuè lóng mén",
            "Carp Jumping Over the Dragon Gate",
        ),
        (
            "",
            "左右烏龍絞柱",
            "Zuǒ yòu wū lóng jiǎo zhù",
            "Dark Dragon Wreathing Around the Pole",
        ),
        ("", "仙人指路", "Xiān rén zhǐ lù", "Fairy Pointing the Way"),
        (
            "",
            "朝天一指香",
            "Cháo tiān yī zhǐ xiāng",
            "Single Incense Pointing to the Sky",
        ),
        (
            "",
            "風掃梅花",
            "Fēng sǎo méi huā",
            "Wind Sweeping Plum Blossoms",
        ),
        ("", "牙笏式", "Yá hù shì", "Holding the Tablet"),
        ("", "合太极", "Hé Tàijí", "Tai Chi Ending Movement"),
    ]
}

const SLOW_SET_VIDEO_ID: &str = "mha0hp_cLHE";

/// Title of the slow set's post for search engines and link previews, which
/// says more than the post's own.
pub const SLOW_SET_TITLE: &str = "Tai Chi Slow Set: The 89 Movements of the Tung Style";

/// The same for its description.
pub const SLOW_SET_DESCRIPTION: &str = "Video of the whole Tung style Slow Set, with its \
    89 movements by name in English, Chinese and pinyin.";

/// The video of a set, as search engines want to know it.
pub struct SetVideo {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// When it was published.
    pub uploaded: &'static str,
    /// Its length.
    pub seconds: u32,
    /// The movements, from when they start.
    pub names: Vec<(&'static str, &'static str, &'static str, &'static str)>,
}

/// The video on the post named `url`, if it has one.
#[must_use]
pub fn set_video(url: &str) -> Option<SetVideo> {
    (url == "the-slow-set").then(|| SetVideo {
        id: SLOW_SET_VIDEO_ID,
        title: SLOW_SET_TITLE,
        description: SLOW_SET_DESCRIPTION,
        uploaded: "2026-08-18T09:45:59-07:00",
        seconds: 1801,
        names: get_slow_set_names(),
    })
}

type Term = (&'static str, &'static str, &'static str);

#[expect(clippy::too_many_lines)]
fn get_glossary_terms() -> Vec<(&'static str, Vec<Term>)> {
    vec![
        (
            "Syllabus",
            vec![
                ("太极拳", "Tàijíquán", "Tai Chi Chuan"),
                ("慢拳", "Màn quán", "slow set"),
                ("快拳", "Kuài quán", "fast set"),
                ("董家", "Dǒng jiā", "Tung family set"),
                ("太极刀", "Tàijí dāo", "Tai Chi knife"),
                ("", "", "Tai Chi sticks"),
                ("太极剑", "Tàijí jiàn", "Tai Chi sword"),
                ("开合 | 開合", "Kāi hé", "opening and closing"),
                ("对练", "Duì liàn", ""),
                ("太极功", "Tàijí gōng", ""),
                ("推手", "Tuīshǒu", "push hands"),
                ("??", "shan shou", ""),
                ("三步", "Sān bù", "three steps"),
                ("大捋", "Dà lǚ", "four corners"),
            ],
        ),
        (
            "Mind and body",
            vec![
                ("意", "yì", "intention"),
                ("身", "shēn", "body"),
                ("腰", "yāo", "waist"),
                ("腿", "tuǐ", "leg"),
                ("手", "shǒu", "hand"),
                ("捶", "chuí", "fist"),
                ("根部", "gēnbù", "roots"),
            ],
        ),
        (
            "Directions",
            vec![
                ("左", "zuǒ", "left"),
                ("右", "yòu", "right"),
                ("下", "xià", "down"),
            ],
        ),
        (
            "Techniques",
            vec![
                ("掤", "pèng", "ward off"),
                ("捋", "lǚ", "roll back"),
                ("擠", "jǐ", "press"),
                ("按", "àn", "push"),
                ("靠", "kào", "shoulder strike"),
                ("肘", "zhǒu", "elbow strike"),
                ("採", "cǎi", "yank"),
                ("靠", "liè", "split"),
                ("分脚", "fēn jiǎo", "side kick"),
                ("蹬脚", "dēng jiǎo", "heel kick"),
            ],
        ),
        (
            "Doers",
            vec![
                ("", "shīfu", "master"),
                ("", "lǎoshī", "teacher"),
                ("", "", "student"),
            ],
        ),
        (
            "Doings",
            vec![
                ("起", "qǐ", "to raise"),
                ("听", "tīng", "to listen"),
                ("停", "tíng", "to stop"),
                ("练习", "liànxí", "to practice"),
                ("面对", "miàn duì", "to face"),
                ("弓腿", "gōng tuǐ", "working leg, bow stand"), // bend your legs?
                ("坐腿", "zuò tuǐ", "sitting on legs"),
                ("转腰", "zhuǎn yāo", "turn your waist"),
                ("转身", "zhuǎn shēn", "turn your body"),
                ("松肩", "sōng jiān", "relax your shoulders"),
                ("??", "sōng kua", "relax your hips/pelvis?"),
                ("进步", "Jìnbù", "step forward"),
                ("上步", "shàng bù", "step again"),
                ("跟步", "gēn bù", "follow step"),
                ("半步", "bàn bù", "half step"),
                ("退步", "tuì bù", "step back"),
                ("下课", "xià kè", "close class"),
            ],
        ),
        (
            "Animals",
            vec![
                ("雀", "què", "bird"),
                ("鹤", "hè", "crane"),
                ("虎", "hǔ ", "tiger"),
                ("猴", "hóu", "monkey"),
                ("马", "mǎ", "horse"),
                ("鸡", "jī", "rooster"),
                ("蛇", "shé", "snake "),
                ("鱼", "yú", "fish"),
                ("龍", "lóng", "dragon"),
                ("", "", "swallow"),
                ("", "", "lion"),
                ("", "", "wasp"),
                ("", "", "ape"),
                ("", "", "cat"),
                ("", "", "mouse"),
            ],
        ),
        (
            "Adjectives",
            vec![("白", "bái", "white"), ("大", "dà", "big")],
        ),
        (
            "Energies",
            vec![
                ("", "zhan", ""),
                ("", "nian", ""),
                ("", "lian", ""),
                ("", "sui", ""),
                ("", "kang", ""),
                ("", "diu", ""),
                ("", "ding", ""),
                ("", "bian", ""),
                ("听劲", "tīng jìn", "listening energy"),
                ("化劲", "huà jìn", "transforming energy"),
                ("拿劲", "ná jìn", "controlling energy"),
                ("发劲", "fā jìn", "releasing energy"),
                ("发劲", "dong jìn", "releasing energy"),
            ],
        ),
        (
            "Sayings",
            vec![
                ("基本", "jīběn", "basics"), // TODO not right categorization
                ("很好", "hěn hǎo", "very good"),
                ("慢慢吃", "màn man chī", "enjoy your meal"),
                ("再来一次", "zàilái yīcì", "one more time"),
            ],
        ),
    ]
}

fn get_proverbs() -> Vec<Term> {
    vec![
        ("隨機應變", "Suíjīyìngbiàn", "Adapt to changing conditions"),
        ("熟能生巧", "Shúnéngshēngqiǎo", "Practice makes perfect"),
        (
            "欲速則不達",
            "Yù sù zé bù dá",
            "Hastiness stands in the way of success",
        ),
        (
            "有人若无人 无人若有人",
            "Yǒu rén ruò wú rén. Wú rén ruò yǒu rén.",
            "Somebody seems like nobody. Nobody seems like somebody.",
        ),
        (
            "你不动，我不动， 你欲动，我先动",
            "Nǐ bù dòng, wǒ bù dòng, nǐ yù dòng, wǒ xiān dòng",
            "You don't move, I don't move. You intend to move, I'll move first.",
        ),
    ]
}

fn set_markup(title: &str, video_id: Option<&str>, names: &[(&str, &str, &str, &str)]) -> Markup {
    html! {
        @if let Some(video_id) = video_id {
            div .video data-video-id=(video_id) {
                // Without JavaScript; the script replaces it with the consent box or the video.
                a .video-fallback href=(format!("https://www.youtube.com/watch?v={video_id}")) {
                    "Watch the video on YouTube"
                }
            }
            script async src=(assets::url(assets::VIDEO_SCRIPT)) {}
        }
        div .names-of-set {
            div .full { h3 { (title) } }
            (name_table(names))
        }
    }
}

fn glossary_markup() -> Markup {
    html! {
        div .names-of-set {
            @for (header, terms) in get_glossary_terms() {
                div .full {
                    h3 { (header) }
                }
                @for (characters, pinyin, translation) in terms {
                    div .characters lang="zh" { (characters) }
                    div .pinyin lang="zh-Latn-pinyin" { (pinyin) }
                    div .english { (translation) }
                }
            }
        }

        div .proverbs {
            div { h3 { "Proverbs" } }

            @for (characters, pinyin, translation) in get_proverbs() {
                div .characters lang="zh" { (characters) }
                div .pinyin lang="zh-Latn-pinyin" { (pinyin) }
                div .english { (translation) }
            }
        }
    }
}

#[must_use]
pub fn get_extra_markup(url: &str) -> Markup {
    match url {
        // 太極拳架子名目
        "the-slow-set" => set_markup(
            "Movements of the Slow Set",
            Some(SLOW_SET_VIDEO_ID),
            &get_slow_set_names(),
        ),
        // TODO: add the video id once the sword set video is published
        "the-sword-set" => set_markup("Movements of the Sword Set", None, &get_sword_names()),
        "chinese-glossary" => glossary_markup(),
        _ => html! {},
    }
}
