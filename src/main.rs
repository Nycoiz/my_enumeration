/*
枚举允许我们列举所有可能的值来定义一个类型
以IP地址的类型为例，IPv4或IPv6
枚举类型可以作为struct的字段
枚举允许将数据附加到枚举的变体中，这样可以不额外创建struc，而且每个变体可以拥有不同的类型以及关联的数据量
枚举也能定义方法，类似于struct
option枚举,用于描述某个值可能存在（某种类型）或不存在的情况
可以直接使用，无需声明
Rust中没有NULL，引入option<T>来表示空
enum Option<T>
{   
    Some(T),
    None
}
option<T>相比于NULL的好处：1、option<T>和T不是相同的数据类型，不能相运算,这样可以避免其他语言中用NULL参与运算导致报错
                         2、想要让option<T>参与运算，要先将其转化为T类型

*/

#[derive(Debug)]
//数据附加到枚举变体中,每个变体附加的数据类型可以不同
enum IP_address
{
    IPv4(u8,u8,u8,u8),
    IPv6(String)
}

enum IP_address_kind
{
    IPv4,
    IPv6
}

//枚举类型作为结构体字段
struct IPIP_address
{
    kind: IP_address_kind,
    address: String
}

enum Message
{
    Quit,
    Move {x: i32, y: i32},
    Write(String),
    Change_Color(i32,i32,i32)
}

//创建方法
impl Message
{
    fn call(&self)
    {

    }
}

fn main() {
    //创建枚举值
    let four=IP_address_kind::IPv4;
    let six=IP_address_kind::IPv6;
    let homee=IP_address::IPv4(192, 168, 0, 1);
    let schooll=IP_address::IPv6(String::from("..1"));
    print!("{:?}",schooll);

    //创建struct实例
    let home=IPIP_address
    {
        kind: IP_address_kind::IPv4,
        address: String::from("192.168.0.1")
    };
    let school=IPIP_address
    {
        kind: IP_address_kind::IPv6,
        address: String::from("..1")
    };

    route(four);
    route(six);
    route(IP_address_kind::IPv4);

    let q=Message::Quit;
    let m=Message::Move { x: 12, y: 24 };
    let w=Message::Write(String::from("hello"));
    let cc=Message::Change_Color(0, 255, 255);

    m.call();

    //option枚举
    let some_number=Some(5);
    let some_string=Some("hello");
    let abseent_number: Option<i32> =None;

    //option<T>不可以参与运算，故下面报错
    let x=Some(5);
    let y=6;
    //let sum =x+y;
    //参与运算必须要进行转化
    let sum=x.unwrap()+y;
    println!("{}",sum);
}

//枚举值作为函数传入值
fn route(address: IP_address_kind)
{

}