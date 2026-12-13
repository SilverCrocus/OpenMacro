//! Open Spoon and the Cutout symbols. Each icon has its own paths so
//! monochrome controls can inherit their pressed, active and disabled colours.

use dioxus::prelude::*;

#[component]
pub fn Icon(name: &'static str) -> Element {
    let body = match name {
        "privacy" => rsx! {
            g { transform:"rotate(-7 16 16)",
                path { d:"M4 8Q4 6 6 5L15 2Q16 1.6 17 2L26 5Q28 5.6 28 8V14Q28 24 17 30Q16 30.6 15 30Q4 24 4 14Z", fill:"#40DAAF" }
                path { d:"M16 3L26 6Q27 6 27 8V15Q26 23 16 29Z", fill:"#20B091" }
                path { d:"M11 15V12A5 5 0 0 1 21 12V15", stroke:"#EBFFF1", "stroke-width":"3", fill:"none" }
                rect { x:"8", y:"13", width:"16", height:"10.5", rx:"3.3", fill:"#0A4343" }
                circle { cx:"16", cy:"18", r:"1.9", fill:"#7CF6BC" }
                path { d:"M16 18L18.7 15.5", stroke:"#7CF6BC", "stroke-width":"1.7" }
            }
        },
        "about" => rsx! {
            g { transform: "rotate(7 16 16)",
                rect { x: "6", y: "5", width: "23", height: "24", rx: "4", fill: "#10A47E" }
                rect { x: "3", y: "3", width: "23", height: "25.5", rx: "4.4", fill: "#46E6AD" }
                path { d: "M7.1 24.4Q5 24.4 5 26.1Q5.2 27.4 7.1 27.4H25V24.4Z", fill: "#E4FFE8" }
                circle { cx: "14.7", cy: "9", r: "2.3", fill: "#07584E" }
                path { d: "M12.6 14H14.7V20H17.3", stroke: "#07584E", "stroke-width": "3.1", fill: "none" }
            }
        },
        "add" | "plus" => rsx! {
            path { d: "M13.3 5.7Q13.3 3 16 3Q18.7 3 18.7 5.7V13.3H26.3Q29 13.3 29 16Q29 18.7 26.3 18.7H18.7V26.3Q18.7 29 16 29Q13.3 29 13.3 26.3V18.7H5.7Q3 18.7 3 16Q3 13.3 5.7 13.3H13.3Z", fill: "currentColor" }
        },
        "ai" => rsx! {
            path { d: "M2 13Q2 9 6 9H7.3L9.8 5.5Q10.8 4.2 13 4.2H17Q18.4 4.2 19 5.5L20.6 9Q21.7 14.6 27 15.2H30V23Q30 28 25 28H7Q2 28 2 23Z", fill: "#B395FF" }
            path { d: "M2 18H30V22.5Q30 28 24.6 28H7Q2 28 2 23Z", fill: "#9271F3" }
            circle { cx: "14.6", cy: "18.1", r: "7.7", fill: "#E3DAFF" }
            g { transform: "translate(6.8 10.3) scale(0.156)",
                path { fill: "#38236D", d: "M82.63 25.47A40.8 40.8 0 1 1 74.53 17.37L56.4 35.5C50.6 33.1 42.85 35.5 36.45 41.9C28 50.35 26.4 61.4 32.55 67.45C38.6 73.6 49.65 72 58.1 63.55C64.5 57.15 66.9 49.4 64.5 43.6Z" }
            }
            g { transform: "translate(26.1 7.1) scale(0.61)",
                path { d: "M-1-9Q0-12 1-9Q2-2 9-1Q12 0 9 1Q2 2 1 9Q0 12-1 9Q-2 2-9 1Q-12 0-9-1Q-2-2-1-9Z", fill: "#FFE784" }
            }
            circle { cx: "6.6", cy: "13.5", r: "1.29", fill: "#422478" }
        },
        "ai-tool" | "sparkles" => rsx! {
            path { d: "M3 21Q3 18 6 18H23Q26 18 25 21Q22 29 14 29Q6 29 3 21Z", fill: "currentColor" }
            g { transform: "translate(17 8.4) scale(0.77)",
                path { d: "M-1-9Q0-12 1-9Q2-2 9-1Q12 0 9 1Q2 2 1 9Q0 12-1 9Q-2 2-9 1Q-12 0-9-1Q-2-2-1-9Z", fill: "currentColor" }
            }
            g { transform: "translate(6 12) scale(0.4)",
                path { d: "M-1-9Q0-12 1-9Q2-2 9-1Q12 0 9 1Q2 2 1 9Q0 12-1 9Q-2 2-9 1Q-12 0-9-1Q-2-2-1-9Z", fill: "currentColor" }
            }
            g { transform: "translate(26.5 14) scale(0.39)",
                path { d: "M-1-9Q0-12 1-9Q2-2 9-1Q12 0 9 1Q2 2 1 9Q0 12-1 9Q-2 2-9 1Q-12 0-9-1Q-2-2-1-9Z", fill: "currentColor" }
            }
        },
        "arrow-up" => rsx! {
            path { d: "M16 28V5M6 15L16 5L26 15", stroke: "currentColor", "stroke-width": "4" }
        },
        "backup" => rsx! {
            g { transform: "rotate(-6 16 16)",
                path { d:"M2 8Q2 4 6 4H12L16 8H26Q30 8 30 12V24Q30 28 26 28H6Q2 28 2 24Z", fill:"#4676E3" }
                rect { x:"6", y:"8", width:"20", height:"13", rx:"2.5", fill:"#D4EDFF" }
                path { d:"M2 15Q2 12 5 12H27Q30 12 30 15V24Q30 28 26 28H6Q2 28 2 24Z", fill:"#73C8FF" }
                path { d:"M13 19L16 16L19 19M16 17V24", stroke:"#103465", "stroke-width":"2.5" }
            }
        },
        "body" | "scale" => rsx! {
            rect { x: "5", y: "3", width: "22", height: "26", rx: "6", fill: "#46E6AD" }
            path { d: "M10 10Q16 6 22 10L20 15H12Z", fill: "#058164" }
            path { d: "M16 14L19 10", stroke: "#FFF1CC", "stroke-width": "1.5", fill: "none" }
            path { d: "M11 20V24M21 20V24", stroke: "#058164", "stroke-width": "2.9", fill: "none" }
        },
        "brand" => rsx! {
            g { transform: "scale(.32)",
                path { fill: "currentColor", d: "M82.63 25.47A40.8 40.8 0 1 1 74.53 17.37L56.4 35.5C50.6 33.1 42.85 35.5 36.45 41.9C28 50.35 26.4 61.4 32.55 67.45C38.6 73.6 49.65 72 58.1 63.55C64.5 57.15 66.9 49.4 64.5 43.6Z" }
            }
        },
        "calendar" | "calendar-check" => rsx! {
            path { d: "M3 11V10Q3 5 8 5H24Q29 5 29 10V11Z", fill: "currentColor" }
            path { d: "M3 14H29V24Q29 29 24 29H8Q3 29 3 24Z M9 17A2 2 0 1 0 9 21A2 2 0 1 0 9 17 M16 17A2 2 0 1 0 16 21A2 2 0 1 0 16 17 M23 17A2 2 0 1 0 23 21A2 2 0 1 0 23 17", fill: "currentColor", "fill-rule": "evenodd", opacity: "0.74" }
            path { d: "M9 3V8M23 3V8", stroke: "currentColor", "stroke-width": "4", fill: "none" }
        },
        "camera" => rsx! {
            path { d: "M6 8H9L12 4H20L23 8H26Q30 8 30 12V24Q30 28 26 28H6Q2 28 2 24V12Q2 8 6 8M23 17A7 7 0 1 0 9 17A7 7 0 1 0 23 17", fill: "currentColor", "fill-rule": "evenodd" }
            circle { cx: "16", cy: "17", r: "4.2", fill: "currentColor", opacity: ".76" }
        },
        "check" => rsx! {
            path { d: "M4 16L12 24L28 7", stroke: "currentColor", "stroke-width": "3.8", fill: "none" }
        },
        "chevron-down" => rsx! {
            path { d: "M6 12L16 22L26 12", stroke: "currentColor", "stroke-width": "3.8", fill: "none" }
        },
        "chevron-left" | "left" => rsx! {
            path { d: "M20 6L10 16L20 26", stroke: "currentColor", "stroke-width": "3.8", fill: "none" }
        },
        "chevron-right" | "right" => rsx! {
            path { d: "M12 6L22 16L12 26", stroke: "currentColor", "stroke-width": "3.8", fill: "none" }
        },
        "close" => rsx! {
            path { d: "M7 7L25 25M7 25L25 7", stroke: "currentColor", "stroke-width": "3.7", fill: "none" }
        },
        "trash" => rsx! {
            path { d: "M4 8H28M12 8V5Q12 3 14 3H18Q20 3 20 5V8M7 8L8.5 26Q8.7 29 12 29H20Q23.3 29 23.5 26L25 8M13 14V23M19 14V23",
                stroke: "currentColor", "stroke-width": "2.7", fill: "none" }
        },
        "copy" => rsx! {
            rect { x: "2", y: "10", width: "19", height: "20", rx: "4", fill: "currentColor", opacity: "0.55" }
            rect { x: "10", y: "2", width: "20", height: "21", rx: "4.8", fill: "currentColor" }
        },
        "dashboard" => rsx! {
            path { d: "M18 3.3A13 13 0 0 1 28.5 19L21.9 17.6A6.4 6.4 0 0 0 18 10Z", fill: "currentColor" }
            path { d: "M26.9 22.7A13 13 0 0 1 5.1 22.7L10.9 19.2A6.2 6.2 0 0 0 21.1 19.2Z", fill: "currentColor", opacity: "0.7" }
            path { d: "M3.5 19A13 13 0 0 1 14 3.3V10A6.4 6.4 0 0 0 10.1 17.6Z", fill: "currentColor", opacity: "0.86" }
            circle { cx: "16", cy: "16", r: "3.15", fill: "currentColor" }
        },
        "database" => rsx! {
            rect { x: "2.6", y: "8", width: "26.8", height: "18", rx: "4", fill: "#EA7345" }
            g { transform: "rotate(9 15 14)",
                rect { x: "8", y: "5", width: "19", height: "16", rx: "3", fill: "#FFF1CC" }
            }
            g { transform: "rotate(-13 12 11)",
                rect { x: "5", y: "4", width: "17", height: "19", rx: "2.9", fill: "#FFF6DE" }
            }
            path { d: "M13 8C6 4 3.2 10 6 16Q9 21 13 19Q17 21 20 15C22 10 19 5.5 13 8Z", fill: "#46E6AD" }
            path { d: "M12 6Q12 0 19 1Q18 6 12 6", fill: "#10A47E" }
            path { d: "M1.7 15Q1.4 12.6 4 12.6H11C14 12.5 13 16 16.5 16H28Q31 16 30.2 19L28.6 26.4Q28 29.5 25 29.5H7Q3.9 29.5 3.5 26Z", fill: "#FFCF55" }
            rect { x: "11", y: "20.2", width: "10", height: "3.1", rx: "1.55", fill: "#A85326" }
        },
        "display" | "palette" => rsx! {
            circle { cx: "20.2", cy: "11", r: "7.6", fill: "#FFCF55" }
            path { d: "M20.2 1V2M28 4l-1 1M29.5 12H31", stroke: "#FFCF55", "stroke-width": "2.15", fill: "none" }
            path { d: "M12 4.6C5 5.8 1 11.7 2.3 19C3.7 27.1 12.9 32.7 21 28.8C25 27 27.2 24.5 28.6 20.4Q29.2 18.6 27.5 19.2C17.4 22.4 9.3 16 13.5 6Q14.2 4.2 12 4.6Z", fill: "#46E6AD" }
            g { transform: "translate(10.2 20.4) scale(0.44)",
                path { d: "M-1-9Q0-12 1-9Q2-2 9-1Q12 0 9 1Q2 2 1 9Q0 12-1 9Q-2 2-9 1Q-12 0-9-1Q-2-2-1-9Z", fill: "#058164" }
            }
            circle { cx: "15.6", cy: "25", r: "1.2", fill: "#058164" }
        },
        "drumstick" => rsx! {
            path { d: "M11 20C6 14 12 4 20 3Q29 2 29 11C29 19 17 25 11 20", fill: "currentColor" }
            path { d: "M13 18L6 25M4 24L8 28", stroke: "currentColor", "stroke-width": "4.2" }
        },
        "eat-out" | "utensils" => rsx! {
            path { d: "M4 27L5.5 16Q2 15 2 11L2.9 3Q3.5 1 5 3L5.6 10H7L7.5 3Q8.3 1 9.4 3L9.8 10H11.3L12 3Q12.9 1 14 3L14.7 11Q15 15 10.6 16L12 27Q12 30 8 30Q4 30 4 27 M20 27L21.5 17C13.6 14.1 18.2 2 24 2C29.8 2 34 14.1 26.3 17L27.8 27Q27.8 30 24 30Q20 30 20 27Z", fill: "currentColor", "fill-rule": "evenodd" }
        },
        "edit" => rsx! {
            g { transform: "rotate(41 16 16)",
                rect { x: "11", y: "0", width: "10", height: "6", rx: "2", fill: "currentColor" }
                path { d: "M11 8H21V24L16 31L11 24Z", fill: "currentColor", opacity: "0.8" }
            }
        },
        "energy" | "balance" => rsx! {
            path { d: "M14 3A13 13 0 1 0 28.8 19H14Z", fill: "#FFCF55" }
            path { d: "M17 2A13 13 0 0 1 30 16H17Z", fill: "#FF724C" }
        },
        "estimates" => rsx! {
            rect { x: "2", y: "17", width: "7", height: "12", rx: "3", fill: "#7CC8FF" }
            rect { x: "12", y: "11", width: "7", height: "18", rx: "3", fill: "#FFCF55" }
            rect { x: "22", y: "4", width: "7", height: "25", rx: "3", fill: "#46E6AD" }
        },
        "fit" => rsx! {
            path { d: "M3 11V4H11M21 4H29V11M29 21V28H21M11 28H3V21", stroke: "currentColor", "stroke-width": "3.6" }
        },
        "flash" => rsx! {
            path { d: "M11 2H24L18 13H26L10 31L13 18H5Z", fill: "currentColor" }
        },
        "goal" | "flag" => rsx! {
            g { transform: "rotate(-16 16 16)",
                rect { x: "4", y: "3", width: "4", height: "28", rx: "2", fill: "#7CC8FF" }
                path { d: "M9 4C15 0 20 9 28 4L24 12L28 18Q20 22 9 17Z", fill: "#B395FF" }
            }
        },
        "habit" | "habits" => rsx! {
            path { d: "M16 3Q22-1 25 6Q32 8 29 16Q32 23 25 25Q22 32 16 29Q10 32 7 25Q0 23 3 16Q0 8 7 6Q10-1 16 3", fill: "#46E6AD" }
            path { d: "M9 16L14 21L23 11", stroke: "#058164", "stroke-width": "3.4", fill: "none" }
        },
        "heart" => rsx! {
            path { d: "M16 29Q2 21 2 12Q2 4 9 4Q14 4 16 9Q19 4 23 4Q30 4 30 12Q30 21 16 29", fill: "#FF78B8" }
            path { d: "M7 16H11L14 11L18 21L21 16H25", stroke: "#71194E", "stroke-width": "2.5" }
        },
        "help" => rsx! {
            circle { cx: "16", cy: "16", r: "14", fill: "#A393F8" }
            path { d: "M11.5 12Q12 8 16 8C22 8 22 14 17.5 16Q16 17 16 19", stroke: "#301D6D", "stroke-width": "3.3", fill: "none" }
            circle { cx: "16", cy: "24", r: "2", fill: "#301D6D" }
        },
        "info" => rsx! {
            circle { cx: "16", cy: "16", r: "14", fill: "currentColor", opacity: ".2" }
            circle { cx: "16", cy: "10", r: "2.5", fill: "currentColor" }
            path { d: "M14 16H16V23H18", stroke: "currentColor", "stroke-width": "3.5" }
        },
        "library" | "book" => rsx! {
            path { d: "M2 6Q2 4 4 4Q10 3 14.6 7V28Q11 25 4 25Q2 25 2 23Z", fill: "currentColor", opacity: "0.63" }
            path { d: "M17.4 7Q22 3.3 28 4Q30 4 30 6V23Q30 25 28 25Q21 25 17.4 28Z M20.4 10Q24 8.2 27.6 8.6V11.8Q24 11.5 20.4 13Z", fill: "currentColor", "fill-rule": "evenodd" }
        },
        "location" | "locate" => rsx! {
            path { d: "M15 3L4 27Q3 30 6 29L16 24L26 29Q29 30 28 27L17 3Q16 1 15 3Z", fill: "currentColor" }
        },
        "log" => rsx! {
            g { transform: "rotate(-8 16 16)",
                rect { x: "6", y: "5", width: "22", height: "24.5", rx: "4", fill: "currentColor", opacity: "0.49" }
                path { d: "M9 2H21Q25 2 25 6V25H9Q7 25 7 27H4V7Q4 2 9 2 M10 8A1.5 1.5 0 0 0 10 11H19A1.5 1.5 0 0 0 19 8Z M10 14A1.5 1.5 0 0 0 10 17H15A1.5 1.5 0 0 0 15 14Z", fill: "currentColor", "fill-rule": "evenodd" }
                path { d: "M4 25V26Q4 30 9 30H27V27H9Q7 27 7 25Z", fill: "currentColor" }
            }
        },
        "macros" | "pie" => rsx! {
            circle { cx: "14.5", cy: "9.5", r: "7.8", fill: "#FF78B8" }
            circle { cx: "23", cy: "21", r: "7.5", fill: "#7CC8FF" }
            circle { cx: "9", cy: "21", r: "7.5", fill: "#FFCF55" }
        },
        "more" => rsx! {
            rect { x: "3", y: "3", width: "11.5", height: "11.5", rx: "5.75", fill: "currentColor" }
            path { d: "M17.4 14.5V9Q17.4 3 23 3H29V9Q29 14.5 23 14.5Z", fill: "currentColor", opacity: "0.74" }
            path { d: "M3 28.9V23Q3 17.4 8.8 17.4H14.5V23Q14.5 29 8.6 29Z", fill: "currentColor", opacity: "0.74" }
            rect { x: "17.4", y: "17.4", width: "11.6", height: "11.6", rx: "5.8", fill: "currentColor" }
        },
        "map" => rsx! {
            path { d: "M3 8L11 4L21 8L29 4V24L21 28L11 24L3 28Z M11 4V24 M21 8V28", stroke: "currentColor", stroke_width: "3.3", fill: "none" }
        },
        "swap" => rsx! {
            path { d: "M4 10H27M21 4L27 10L21 16 M28 22H5M11 16L5 22L11 28", stroke: "currentColor", stroke_width: "3.3", fill: "none" }
        },
        "list" => rsx! {
            path { d: "M4 7H5M11 7H28M4 16H5M11 16H28M4 25H5M11 25H28", stroke: "currentColor", stroke_width: "3.3", fill: "none" }
        },
        "favorite" | "favorite-fill" => rsx! {
            path {
                d: "M13.9 4.6Q16 0 18.1 4.6L21 10.1L27.1 11Q32 11.8 28.4 15.4L24.1 19.6L25.1 25.7Q25.8 30.6 21.4 28.3L16 25.4L10.6 28.3Q6.2 30.6 6.9 25.7L7.9 19.6L3.6 15.4Q0 11.8 4.9 11L11 10.1Z",
                transform: "translate(1.6 1.6) scale(.9)",
                stroke: "currentColor", stroke_width: "3",
                fill: if name == "favorite-fill" { "currentColor" } else { "none" },
            }
        },
        "repeat" => rsx! {
            path { d: "M4 16A12 12 0 1 1 7.5 24.5M4 7.5V16H12.5", stroke: "currentColor", stroke_width: "3.5", fill: "none" }
            path { d: "M24.5 8L18 14C15 13 12 16.6 13.8 18.5S19.6 18 19.1 15.2L26 10Z", fill: "currentColor" }
        },
        "minus" => rsx! {
            rect { x: "3", y: "13.3", width: "26", height: "5.4", rx: "2.7", fill: "currentColor" }
        },
        "nearby" => rsx! {
            path { d: "M16 30C13 30 3.5 18.8 3.5 13.1A12.5 12.5 0 1 1 28.5 13.1C28.5 18.8 19 30 16 30Z M23.6 6.3L17.8 12C15.6 11 13 12.3 11.4 14C9.4 16.3 9.4 18.9 11 20.2C12.8 21.5 15.8 20.4 17.2 18.6Q19.5 16.3 19 14L25.1 8Q24.5 6.9 23.6 6.3Z", fill: "currentColor", "fill-rule": "evenodd" }
        },
        "nutrition" | "leaf" => rsx! {
            path { d: "M3 18C5 2 21 8 28 2Q32 28 11 28Q8 28 6 25L22 11L5 22Z", fill: "#BDF073" }
            path { d: "M3 29L14 18", stroke: "#10A47E", "stroke-width": "3.4", fill: "none" }
        },
        "photo" | "image" => rsx! {
            path { d: "M3 18V8Q3 3 8 3H24Q29 3 29 8V18L23 12Q21 10 19 12L13 18L10 15Q8 13 6 15Z M12 10A3 3 0 1 1 6 10A3 3 0 1 1 12 10", fill: "currentColor", "fill-rule": "evenodd", opacity: "0.7" }
            path { d: "M3 22L8 17L13 22L21 14L29 22V24Q29 29 24 29H8Q3 29 3 24Z", fill: "currentColor" }
        },
        "plan" => rsx! {
            path { d: "M5 27.6V6Q5 3.7 7.2 3.7Q9.3 3.7 9.3 6V27.6Q9.3 30 7.2 30Q5 30 5 27.6Z", fill: "currentColor", opacity: "0.64" }
            path { d: "M11.6 4.1C18.1 1 21.3 9.6 28 5Q30.1 3.4 29.6 6L27.6 12L29.3 17.5Q29.9 19.3 28.1 20C21 24 18.8 15.5 11.6 18.9Z", fill: "currentColor" }
        },
        "program" => rsx! {
            rect { x: "3", y: "4", width: "26", height: "8", rx: "4", fill: "#46E6AD" }
            rect { x: "3", y: "14", width: "17", height: "6", rx: "3", fill: "#7CC8FF" }
            rect { x: "3", y: "22", width: "21", height: "6", rx: "3", fill: "#B395FF" }
        },
        "quick-add" | "bolt" => rsx! {
            path { d: "M15 3Q16 2 18 2H24Q26 2 25 4L19 13H26Q28 13 27 15L13 30Q11 32 11 29L13 19H5Q3 19 4 17Z", fill: "currentColor" }
        },
        "ruler" => rsx! {
            rect { x: "2", y: "9", width: "28", height: "15", rx: "4", fill: "#8CA6FF" }
            path { d: "M9 9V15M16 9V18M23 9V15", stroke: "#253659", "stroke-width": "2.8" }
        },
        "scan" | "barcode" => rsx! {
            path { d: "M3 11V7Q3 3 7 3H11M21 3H25Q29 3 29 7V11M3 21V25Q3 29 7 29H11M21 29H25Q29 29 29 25V21", stroke: "currentColor", "stroke-width": "3.3", fill: "none" }
            rect { x: "8", y: "9", width: "3", height: "14", rx: "1.5", fill: "currentColor" }
            rect { x: "13.5", y: "9", width: "5.4", height: "14", rx: "2", fill: "currentColor" }
            rect { x: "21.5", y: "9", width: "2.5", height: "14", rx: "1.2", fill: "currentColor" }
        },
        "search" => rsx! {
            path { d: "M20 23A11.6 11.6 0 1 1 23 20L29.6 26.4A2.3 2.3 0 0 1 26.4 29.6Z M21.5 13.5A8 8 0 1 1 5.5 13.5A8 8 0 1 1 21.5 13.5", fill: "currentColor", "fill-rule": "evenodd" }
            path { d: "M9.7 14Q9.5 10.9 13.4 9.5", stroke: "currentColor", "stroke-width": "2.4", opacity: "0.6", fill: "none" }
        },
        "send" => rsx! {
            path { d: "M3 13L28 2Q30 1 30 4L20 29Q19 31 17 29L13.6 20L23 9L12 17.6L3 16Q0 15 3 13", fill: "currentColor" }
        },
        "settings" | "sliders" => rsx! {
            path { d: "M4 9H28M4 23H28", stroke: "currentColor", "stroke-width": "3.9", opacity: "0.6", fill: "none" }
            circle { cx: "11", cy: "9", r: "5", fill: "currentColor" }
            circle { cx: "22", cy: "23", r: "5", fill: "currentColor" }
        },
        "streak" | "flame" => rsx! {
            path { d: "M14.2 1.7Q14.3.2 15.7.9C22.2 4.5 23.8 10.7 23 14.9C24.8 13.8 25.8 11.8 26 10.6C32.6 19.3 28.2 31.1 15.5 31.1C5.5 31.1-1.6 22.4 4.7 12Q5.5 15.3 7.4 16Q7.5 12.4 11 9Q14.8 5.5 14.2 1.7Z", fill: "#FF693C" }
            path { d: "M4.3 9.6C3.1 6.4 6.2 3.6 9.4 3.4Q10.3 7.3 4.3 9.6", fill: "#FFCF55" }
            path { d: "M5.7 24.8Q11 24 14.7 16L18.5 7.2Q21.6 12 20 18.7L24.5 16.4Q27.3 27.5 16.4 31Q9.4 31.6 5.7 24.8Z", fill: "#FFCF55" }
            path { d: "M25.7 11.8L18.4 19.2C16.3 18.2 13.7 18.7 11.4 21.2C9 23.9 9.1 26.6 10.8 27.9C12.7 29.4 15.9 28.4 18.1 25.8Q20.1 23.5 19.9 21.4L27.1 14.3Z", fill: "#101A31" }
        },
        "trend" => rsx! {
            path { d: "M3 26V19L11 12L17 16L28 5V25Q28 29 24 29H6Z", fill: "#B395FF", opacity: "0.45" }
            path { d: "M3 19L11 11L17 15L28 5M21 5H28V12", stroke: "#B395FF", "stroke-width": "3.2", fill: "none" }
        },
        "type" => rsx! {
            path { d: "M5 10V6H27V10M16 7V26M11 26H21", stroke: "currentColor", "stroke-width": "4", fill: "none" }
        },
        "undo" | "retake" => rsx! {
            path { d: "M11 3Q13 1 13 4V9C25 9 29 14 29 24Q28.4 28 26.6 24Q23 16 13 17V22Q13 25 11 23L2 14Q1 13 2 12Z", fill: "currentColor" }
        },
        "user" => rsx! {
            circle { cx: "16", cy: "10", r: "7", fill: "currentColor" }
            path { d: "M4 27Q5 19 16 19Q27 19 28 27Q28 29 26 29H6Q4 29 4 27", fill: "currentColor", opacity: ".72" }
        },
        "water" | "drop" => rsx! {
            path { d: "M16 1Q5 13 5 19C5 33 27 34 27 19Q27 13 16 1Z", fill: "#7CC8FF" }
            path { d: "M10 19Q10 23 14 24", stroke: "#fff", "stroke-width": "2.9", fill: "none" }
        },
        "wheat" => rsx! {
            path { d: "M16 0Q9 6 16 11Q23 6 16 0M4 7Q5 17 14 17Q14 9 4 7M28 7Q27 17 18 17Q18 9 28 7M4 17Q5 26 14 26Q14 19 4 17M28 17Q27 26 18 26Q18 19 28 17", fill: "currentColor" }
            path { d: "M16 17V30", stroke: "currentColor", "stroke-width": "3" }
        },
        _ => return rsx! {},
    };
    rsx! {
        svg {
            class: "icon icon-{name}",
            "aria-hidden": "true",
            "viewBox": "0 0 32 32",
            fill: "none",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            {body}
        }
    }
}
